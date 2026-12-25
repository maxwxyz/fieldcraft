//! Mass, centre of mass and inertia tensor of a model, from the elements' mass matrices.
//!
//! One calculation for every place that names these values: a frequency solve
//! ([`crate::solve_frequency`], from its mesh) and the mass check before a solve
//! ([`model_mass`], from the model, with no step and no elastic constants).
//!
//! **Rigid-body mass.** The kinetic energy of an element in a rigid motion, a translation t and a
//! rotation θ about a point p, is ½ [t θ] G [t θ]ᵀ with G = Rᵀ M R, where M is the element's mass
//! matrix and the columns of R are the nodal values of the six unit rigid motions (R. D. Cook,
//! D. S. Malkus, M. E. Plesha, R. J. Witt, *Concepts and Applications of Finite Element Analysis*,
//! 4th ed., Wiley 2002, ch. 11). For a body, G holds its mass, its first moments and its inertia
//! tensor about p (J. L. Meriam, L. G. Kraige, *Engineering Mechanics: Dynamics*, Wiley, app. B),
//! so the element's own quadrature gives them and nothing is integrated a second way. Moving p
//! (the parallel axis theorem) is a change of basis of the rotations.
//!
//! **Sign.** The tensor's off-diagonal components are those of J in H = J ω, as for a point mass
//! ([`fieldcraft_model::PointMass::inertia`]): I_xy = −∫ x y dm.
//!
//! **What each element counts**
//! - Solids: ∫ ρ dV over the element as its nodes shape it.
//! - 2D continua: the thickness, centred on the XY plane, or the full circumference about Y. An
//!   element holds the second moments S of its mass over its own plane. Across a thickness h the
//!   body adds m h²/12 to S_zz; revolved, it has S_xx = S_zz = S_rr/2 and its centre on the axis.
//! - Trusses: ρ A along the line, with no inertia of the cross-section about it (a rod section has
//!   an area and no shape).
//! - Beams: ρ A and the rotary inertia their mass matrix has. Euler–Bernoulli beams have none in
//!   bending ([`fieldcraft_fem::beam`]).
//! - Shells: ρ t and the rotary inertia of the thickness, at the mid-surface, so off the nodes by
//!   the section's offset. The drilling rotation, about the normal, is left out: the element gives
//!   it an inertia only to keep the mass matrix positive definite ([`fieldcraft_fem::shell`]), and
//!   no part of the body has it.
//! - Point masses: their mass and inertia at every node of their target.
//!
//! Lumped matrices give the lumped model's values: the same mass, all of it at the nodes (an offset
//! shell's too, which has its centre off them only in the consistent matrix).

use std::collections::{BTreeMap, BTreeSet};

use fieldcraft_fem::beam::BeamSection;
use fieldcraft_fem::dense::Matrix;
use fieldcraft_fem::element::{Formulation, Solid};
use fieldcraft_fem::plane::{Plane, Theory};
use fieldcraft_fem::shell::ShellSection;
use fieldcraft_fem::truss::Truss;
use fieldcraft_fem::{DofKind, DofSet};
use fieldcraft_model::linalg::symmetric_eigen;
use fieldcraft_model::{Elastic, ElementKind, Extent, Material, Model, SectionKind, Target};
use fieldcraft_parallel as parallel;

use crate::analysis::{GRAIN, MassKind, ROUND};
use crate::system::{Mesh, Section, Structural, StructuralKernel, diagonal, translation_kinds};
use crate::{Error, Result};

type Vec3 = [f64; 3];
type Mat3 = [[f64; 3]; 3];

const AXES: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The displacement of the point at `x` from the axis under a unit rotation about axis `a`.
pub(crate) fn rotated(a: usize, x: Vec3) -> Vec3 {
    AXES.get(a).map_or([0.0; 3], |e| cross(*e, x))
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The rigid-body mass of a body about a point: G = Rᵀ M R of the module docs.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RigidMass {
    /// The point the rotations turn about.
    at: Vec3,
    /// The mass that resists a translation along X, Y and Z (they differ only with point masses
    /// that have one per direction).
    axis: Vec3,
    /// The mass: the mean over the translations the model has.
    mass: f64,
    /// Mass times the centre's position from `at`.
    moment: Vec3,
    /// Between the translations (rows) and the rotations about `at` (columns).
    coupling: Mat3,
    /// The inertia tensor about `at`.
    inertia: Mat3,
}

/// Principal moments of inertia, smallest first, and the unit direction of each: a right-handed
/// set, the first two with their largest component positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Principal {
    pub moments: Vec3,
    pub axes: Mat3,
}

impl RigidMass {
    /// A body with the same mass in every direction, from its mass, first moments and second
    /// moments S = ∫ ρ r rᵀ dV about `at`: J = tr(S) 1 − S.
    fn of_body(at: Vec3, mass: f64, moment: Vec3, second: &Mat3) -> RigidMass {
        let trace = second[0][0] + second[1][1] + second[2][2];
        let turned = AXES.map(|e| cross(e, moment));
        RigidMass {
            at,
            axis: [mass; 3],
            mass,
            moment,
            coupling: std::array::from_fn(|d| std::array::from_fn(|a| turned[a][d])),
            inertia: std::array::from_fn(|a| std::array::from_fn(|b| if a == b { trace - second[a][a] } else { -second[a][b] })),
        }
    }

    pub fn mass(&self) -> f64 {
        self.mass
    }

    /// The mass along X, Y and Z.
    pub fn axis(&self) -> Vec3 {
        self.axis
    }

    /// The centre of mass (the origin for a body without mass).
    pub fn center(&self) -> Vec3 {
        if self.mass > 0.0 { std::array::from_fn(|k| self.at[k] + self.moment[k] / self.mass) } else { [0.0; 3] }
    }

    /// The inertia tensor about `point`.
    pub fn inertia_about(&self, point: Vec3) -> Mat3 {
        self.moved(point).inertia
    }

    /// The principal moments about the centre of mass; `None` when the tensor is not finite.
    pub fn principal(&self) -> Option<Principal> {
        let j = self.inertia_about(self.center());
        let scale = j.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        if scale == 0.0 {
            return Some(Principal { moments: [0.0; 3], axes: AXES });
        }
        let (values, vectors) = symmetric_eigen(&j.map(|row| row.map(|v| v / scale)))?;
        let mut order = [0, 1, 2];
        order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
        let direction = |k: usize| {
            let v: Vec3 = std::array::from_fn(|r| vectors[r][k]);
            let largest = v.iter().fold(0.0f64, |m, c| if c.abs() > m.abs() { *c } else { m });
            if largest < 0.0 { v.map(|c| -c) } else { v }
        };
        let (first, second) = (direction(order[0]), direction(order[1]));
        Some(Principal { moments: order.map(|k| values[k] * scale), axes: [first, second, cross(first, second)] })
    }

    /// The same body about `point`: a rotation θ about it is θ about `at` and the translation
    /// θ × (at − point).
    fn moved(&self, point: Vec3) -> RigidMass {
        let d = sub(self.at, point);
        // carried[a]: the translation a unit rotation about axis `a` through `point` gives `at`.
        let carried = AXES.map(|e| cross(e, d));
        let coupling = std::array::from_fn(|r| std::array::from_fn(|a| self.coupling[r][a] + self.axis[r] * carried[a][r]));
        let inertia = std::array::from_fn(|a| {
            std::array::from_fn(|b| {
                self.inertia[a][b]
                    + (0..3)
                        .map(|r| {
                            carried[a][r] * self.coupling[r][b] + self.coupling[r][a] * carried[b][r] + self.axis[r] * carried[a][r] * carried[b][r]
                        })
                        .sum::<f64>()
            })
        });
        RigidMass {
            at: point,
            axis: self.axis,
            mass: self.mass,
            moment: std::array::from_fn(|k| self.moment[k] + self.mass * d[k]),
            coupling,
            inertia,
        }
    }

    /// The body with every mass times `factor` (a density, for a body of unit density).
    fn times(&self, factor: f64) -> RigidMass {
        RigidMass {
            at: self.at,
            axis: self.axis.map(|v| v * factor),
            mass: self.mass * factor,
            moment: self.moment.map(|v| v * factor),
            coupling: self.coupling.map(|r| r.map(|v| v * factor)),
            inertia: self.inertia.map(|r| r.map(|v| v * factor)),
        }
    }

    /// Whether nothing with mass or inertia was added.
    fn is_empty(&self) -> bool {
        self.axis == [0.0; 3] && self.inertia == [[0.0; 3]; 3]
    }

    /// Add `part`. The sum is kept about the first part's point, which is on the body, so a model
    /// far from the origin loses no digits.
    fn add(&mut self, part: &RigidMass) {
        if self.is_empty() {
            *self = *part;
            return;
        }
        let p = part.moved(self.at);
        self.mass += p.mass;
        for k in 0..3 {
            self.axis[k] += p.axis[k];
            self.moment[k] += p.moment[k];
            for l in 0..3 {
                self.coupling[k][l] += p.coupling[k][l];
                self.inertia[k][l] += p.inertia[k][l];
            }
        }
    }

    fn is_finite(&self) -> bool {
        let all = self.axis.iter().chain(&self.moment).chain(self.coupling.iter().flatten()).chain(self.inertia.iter().flatten());
        self.mass.is_finite() && all.into_iter().all(|v| v.is_finite())
    }
}

/// What an element is, for its mass.
#[derive(Debug, Clone, Copy)]
enum Body {
    Solid,
    Plane(Theory),
    Truss { area: f64 },
    Structural(Section),
}

/// Σ m_ij, Σ m_ij x_j and Σ m_ij x_i x_jᵀ of a mass matrix over one unknown per node: ∫ ρ dV,
/// ∫ ρ x dV and ∫ ρ x xᵀ dV, as the shape functions reproduce the coordinates.
fn moments(m: &Matrix, x: &[Vec3]) -> (f64, Vec3, Mat3) {
    let (mut mass, mut first, mut second) = (0.0, [0.0; 3], [[0.0; 3]; 3]);
    for (i, xi) in x.iter().enumerate() {
        let (mut row, mut row_x) = (0.0, [0.0; 3]);
        for (j, xj) in x.iter().enumerate() {
            let v = m.get(i, j);
            row += v;
            for k in 0..3 {
                row_x[k] += v * xj[k];
            }
        }
        mass += row;
        for k in 0..3 {
            first[k] += row_x[k];
            for l in 0..3 {
                second[k][l] += xi[k] * row_x[l];
            }
        }
    }
    (mass, first, second)
}

/// The body a meridian of mass `m`, axial first moment `first` and second moments S_rr and S_yy
/// sweeps about the Y axis, about `at` on the axis.
fn revolved(at: Vec3, m: f64, first: f64, rr: f64, yy: f64) -> RigidMass {
    RigidMass::of_body(at, m, [0.0, first, 0.0], &[[rr / 2.0, 0.0, 0.0], [0.0, yy, 0.0], [0.0, 0.0, rr / 2.0]])
}

/// The rigid-body mass of one element of unit density.
fn element(kind: ElementKind, xyz: &[Vec3], body: &Body, mass: MassKind) -> fieldcraft_fem::Result<RigidMass> {
    let at = xyz.first().copied().unwrap_or_default();
    let on_axis = [0.0, at[1], 0.0];
    let from = |p: Vec3| -> Vec<Vec3> { xyz.iter().map(|x| sub(*x, p)).collect() };
    // Mass matrices of one unknown per node.
    let scalar = |consistent: fieldcraft_fem::Result<Matrix>, lumped: &dyn Fn() -> fieldcraft_fem::Result<Vec<f64>>| match mass {
        MassKind::Consistent => consistent,
        MassKind::Lumped => Ok(diagonal(&lumped()?)),
    };
    Ok(match body {
        Body::Solid => {
            let e = Solid::new(kind, xyz, Formulation::Full)?;
            let (m, first, second) = moments(&scalar(e.mass(1.0), &|| e.lumped_mass(1.0))?, &from(at));
            RigidMass::of_body(at, m, first, &second)
        }
        Body::Truss { area } => {
            let e = Truss::new(kind, xyz)?;
            let (m, first, second) = moments(&scalar(e.mass(1.0, *area), &|| e.lumped_mass(1.0, *area))?, &from(at));
            RigidMass::of_body(at, m, first, &second)
        }
        Body::Plane(theory) => {
            let e = Plane::new(kind, xyz, Formulation::Full, *theory)?;
            let matrix = scalar(e.mass(1.0), &|| e.lumped_mass(1.0))?;
            match theory.extent() {
                Extent::Thickness(h) => {
                    let (m, first, mut second) = moments(&matrix, &from(at));
                    second[2][2] += m * h * h / 12.0;
                    RigidMass::of_body(at, m, first, &second)
                }
                Extent::Revolved => {
                    let (m, first, second) = moments(&matrix, &from(on_axis));
                    revolved(on_axis, m, first[1], second[0][0], second[1][1])
                }
            }
        }
        Body::Structural(section) => {
            let kernel = StructuralKernel::new(kind, xyz, section)?;
            let matrix = kernel.mass(1.0, mass)?;
            match &kernel {
                StructuralKernel::AxiShell(shell) => {
                    // The axial translation's block, and the rotary inertia of the thickness, which
                    // spreads the mass along the normal.
                    let block = |kind: usize| {
                        let mut m = Matrix::zeros(xyz.len());
                        for i in 0..xyz.len() {
                            for j in 0..xyz.len() {
                                m.add(i, j, matrix.get(6 * i + kind, 6 * j + kind));
                            }
                        }
                        m
                    };
                    let (m, first, second) = moments(&block(1), &from(on_axis));
                    let (rotary, ..) = moments(&block(5), &from(on_axis));
                    let normal = shell.axes()[2];
                    revolved(on_axis, m, first[1], second[0][0] + rotary * normal[0] * normal[0], second[1][1] + rotary * normal[1] * normal[1])
                }
                StructuralKernel::Shell(shell) => six_dof(&matrix, at, &from(at), Some(shell.axes()[2])),
                StructuralKernel::Beam(_) | StructuralKernel::Beam3(_) => six_dof(&matrix, at, &from(at), None),
            }
        }
    })
}

/// G = Rᵀ M R of a mass matrix over three translations and three rotations per node, the nodes at
/// `x` from `at`. `normal`: a shell's, whose drilling rotation carries no mass of the body.
fn six_dof(m: &Matrix, at: Vec3, x: &[Vec3], normal: Option<Vec3>) -> RigidMass {
    let mut g = [[0.0; 6]; 6];
    let motions: [Vec<f64>; 6] = std::array::from_fn(|k| {
        x.iter()
            .flat_map(|x| {
                let (translation, rotation) = match AXES.get(k) {
                    Some(e) => (*e, [0.0; 3]),
                    None => {
                        let e = AXES[k % 3];
                        (cross(e, *x), normal.map_or(e, |n| sub(e, drilling_part(e, n))))
                    }
                };
                translation.into_iter().chain(rotation)
            })
            .collect()
    });
    for (b, motion) in motions.iter().enumerate() {
        let force = m.mul_vec(motion);
        for (a, other) in motions.iter().enumerate() {
            g[a][b] = other.iter().zip(&force).map(|(u, f)| u * f).sum();
        }
    }
    let axis = [g[0][0], g[1][1], g[2][2]];
    // Two of the products hold each first moment: m x couples Uy with Rz and Uz with Ry.
    let moment = [(g[1][5] - g[2][4]) / 2.0, (g[2][3] - g[0][5]) / 2.0, (g[0][4] - g[1][3]) / 2.0];
    RigidMass {
        at,
        axis,
        mass: axis.iter().sum::<f64>() / 3.0,
        moment,
        coupling: std::array::from_fn(|r| std::array::from_fn(|a| g[r][a + 3])),
        inertia: std::array::from_fn(|a| std::array::from_fn(|b| 0.5 * (g[a + 3][b + 3] + g[b + 3][a + 3]))),
    }
}

/// The part of a rotation about the unit vector `normal`.
fn drilling_part(rotation: Vec3, normal: Vec3) -> Vec3 {
    let along = rotation[0] * normal[0] + rotation[1] * normal[1] + rotation[2] * normal[2];
    normal.map(|n| along * n)
}

/// A point mass at `at`, on the `translations` its model has; their mean is its mass.
fn point(at: Vec3, axis: Vec3, inertia: Mat3, translations: DofSet) -> RigidMass {
    let has = |d: usize| DofKind::translation(d).is_some_and(|k| translations.contains(k));
    let axis: Vec3 = std::array::from_fn(|d| if has(d) { axis[d] } else { 0.0 });
    let count = (0..3).filter(|d| has(*d)).count().max(1);
    RigidMass { at, axis, mass: axis.iter().sum::<f64>() / count as f64, inertia, ..RigidMass::default() }
}

/// What `compute` gives for each element, computed a round at a time on threads and handed to `each` in order.
fn in_order<T: Send>(count: usize, compute: impl Fn(usize) -> Result<T> + Sync + Send, mut each: impl FnMut(usize, &T)) -> Result<()> {
    for round in parallel::blocks(count, ROUND) {
        fieldcraft_model::progress::check()?;
        let start = round.start;
        let parts: Vec<T> = parallel::map_grained(round.len(), GRAIN, |i| compute(start + i)).into_iter().collect::<Result<_>>()?;
        for (i, part) in parts.iter().enumerate() {
            each(start + i, part);
        }
    }
    Ok(())
}

fn index() -> Error {
    Error::Internal("element index".into())
}

fn density(label: u32, density: Option<f64>) -> Result<f64> {
    density.ok_or_else(|| Error::Invalid(format!("element {label} has no density")))
}

fn finite(m: RigidMass) -> Result<RigidMass> {
    if m.is_finite() { Ok(m) } else { Err(Error::Invalid("the mass or inertia of the model is not finite".into())) }
}

/// The rigid-body mass of a solver mesh: that of [`model_mass`]'s total for the same model, bit
/// for bit.
pub(crate) fn mesh_mass(mesh: &Mesh, mass: MassKind) -> Result<RigidMass> {
    let mut total = RigidMass::default();
    let solids = |i: usize| {
        let e = mesh.elements.get(i).ok_or_else(index)?;
        let body = e.theory.map_or(Body::Solid, Body::Plane);
        let rho = density(e.label, e.density)?;
        Ok(element(e.kind, &e.xyz, &body, mass).map_err(|err| Error::element(e.label, err))?.times(rho))
    };
    in_order(mesh.elements.len(), solids, |_, part| total.add(part))?;
    let trusses = |i: usize| {
        let t = mesh.trusses.get(i).ok_or_else(index)?;
        let rho = density(t.label, t.density)?;
        Ok(element(t.kind, &t.xyz, &Body::Truss { area: t.area }, mass).map_err(|err| Error::element(t.label, err))?.times(rho))
    };
    in_order(mesh.trusses.len(), trusses, |_, part| total.add(part))?;
    let structural = |i: usize| {
        let s = mesh.structural.get(i).ok_or_else(index)?;
        let rho = density(s.label, s.density)?;
        Ok(element(s.kind, &s.xyz, &Body::Structural(s.section), mass).map_err(|err| Error::element(s.label, err))?.times(rho))
    };
    in_order(mesh.structural.len(), structural, |_, part| total.add(part))?;
    for p in &mesh.discrete.masses {
        let dofs = p.translations.iter().map(|t| t.0).chain(p.rotations.iter().map(|r| r.1));
        let Some((slot, _)) = dofs.into_iter().next().and_then(|d| mesh.layout.locate(d)) else { continue };
        let mut axis = [0.0; 3];
        for (dof, m) in &p.translations {
            if let Some(v) = mesh.kind(*dof).and_then(DofKind::direction).and_then(|d| axis.get_mut(d)) {
                *v = *m;
            }
        }
        total.add(&point(mesh.slot_xyz(slot)?, axis, p.inertia, mesh.translation_kinds()));
    }
    finite(total)
}

/// M r of the drilling inertia of the shells, for unit rotations r about X, Y and Z: what the
/// assembled mass matrix has of a rigid rotation and [`mesh_mass`] leaves out. Over the full
/// vectors of the mesh; `None` without shells.
pub(crate) fn drilling_products(mesh: &Mesh, mass: MassKind) -> Result<Option<[Vec<f64>; 3]>> {
    let shells: Vec<&Structural> = mesh.structural.iter().filter(|s| matches!(s.section, Section::Shell(_))).collect();
    if shells.is_empty() {
        return Ok(None);
    }
    let forces = |i: usize| -> Result<[Vec<f64>; 3]> {
        let s = shells.get(i).ok_or_else(index)?;
        let kernel = s.kernel()?;
        let StructuralKernel::Shell(shell) = &kernel else { return Ok(Default::default()) };
        let matrix = kernel.mass(density(s.label, s.density)?, mass).map_err(|err| Error::element(s.label, err))?;
        let normal = shell.axes()[2];
        Ok(AXES.map(|e| {
            let turned = drilling_part(e, normal);
            let motion: Vec<f64> = s.nodes.iter().flat_map(|_| [0.0; 3].into_iter().chain(turned)).collect();
            matrix.mul_vec(&motion)
        }))
    };
    let mut out: [Vec<f64>; 3] = std::array::from_fn(|_| vec![0.0; mesh.dofs()]);
    in_order(shells.len(), forces, |i, forces| {
        let Some(s) = shells.get(i) else { return };
        for (products, force) in out.iter_mut().zip(forces) {
            for (node, f) in s.nodes.iter().zip(force.chunks_exact(6)) {
                for (d, v) in f.iter().enumerate() {
                    if let Some(x) = DofKind::from_direction(d).and_then(|k| mesh.layout.dof(*node, k)).and_then(|dof| products.get_mut(dof)) {
                        *x += v;
                    }
                }
            }
        }
    })?;
    Ok(Some(out))
}

/// What the elements of a model are grouped by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MassBy {
    Section,
    /// The body of the geometry the elements mesh.
    Body,
    /// The part instance whose body the elements mesh.
    Instance,
}

/// The mass of some of a model's elements.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElementGroup {
    /// The section, body or instance; `None` for elements that mesh no named body or instance.
    pub name: Option<String>,
    pub elements: usize,
    /// The volume the elements fill, those without a density too.
    pub volume: f64,
    /// Of the elements with a density.
    pub mass: RigidMass,
    /// Elements whose material has no density.
    pub without_density: usize,
}

/// A point mass definition's copies.
#[derive(Debug, Clone, PartialEq)]
pub struct PointMasses {
    pub name: String,
    pub nodes: usize,
    pub mass: RigidMass,
}

/// The mass of a model, from its mesh, sections and densities ([`model_mass`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelMass {
    /// Every element with a density, and the point masses.
    pub total: RigidMass,
    /// The volume of every element with a section.
    pub volume: f64,
    pub elements: usize,
    /// By [`MassBy`], in name order, the elements of no name last; empty when not asked for.
    pub groups: Vec<ElementGroup>,
    pub points: Vec<PointMasses>,
    /// Elements whose material has no density or is missing, by material.
    pub without_density: BTreeMap<String, Vec<u32>>,
    /// Elements of no section, but for the cells of fluid regions.
    pub without_section: Vec<u32>,
    /// Elements that more than one section has: counted once, in the first by name.
    pub in_two_sections: Vec<u32>,
    /// Cells of fluid regions, which are not structure.
    pub fluid_cells: usize,
}

impl ModelMass {
    /// Whether every element is counted, once and with a density.
    pub fn is_complete(&self) -> bool {
        self.without_density.is_empty() && self.without_section.is_empty() && self.in_two_sections.is_empty()
    }
}

/// The order a solver mesh keeps its elements in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    Continuum,
    Truss,
    Structural,
}

/// A section of the model, for its elements' mass.
struct Carrier<'a> {
    name: &'a str,
    material: &'a str,
    density: Option<f64>,
    class: Class,
    body: Body,
}

/// Elastic constants for a section whose material has none its element takes: mass does not depend
/// on them, but for how a lumped Timoshenko beam shares its rotary inertia.
const UNIT_ELASTIC: Elastic = Elastic::Isotropic { young: 1.0, poisson: 0.0 };

fn carrier<'a>(name: &'a str, section: &'a fieldcraft_model::Section, material: Option<&Material>) -> Result<Carrier<'a>> {
    let elastic = material.and_then(|m| m.elastic.as_ref()).unwrap_or(&UNIT_ELASTIC);
    let bad = |e: fieldcraft_fem::Error| Error::Invalid(format!("section `{name}`: {e}"));
    let shell = |thickness: f64, offset: f64| {
        ShellSection::new(thickness, offset, elastic).or_else(|_| ShellSection::new(thickness, offset, &UNIT_ELASTIC)).map_err(bad)
    };
    let (class, body) = match &section.kind {
        SectionKind::Shell { thickness, offset, .. } => (Class::Structural, Body::Structural(Section::Shell(shell(*thickness, *offset)?))),
        SectionKind::AxisymmetricShell { thickness } => (Class::Structural, Body::Structural(Section::AxiShell(shell(*thickness, 0.0)?))),
        SectionKind::Beam { profile, orientation } => {
            let theory = section.formulation.beam_theory;
            let beam = BeamSection::new(profile, elastic, theory).or_else(|_| BeamSection::new(profile, &UNIT_ELASTIC, theory)).map_err(bad)?;
            (Class::Structural, Body::Structural(Section::Beam { section: beam, orientation: *orientation }))
        }
        SectionKind::Rod { area } => (Class::Truss, Body::Truss { area: *area }),
        // The bounding planes of generalized plane strain have no mass, wherever they turn about.
        kind => (Class::Continuum, Theory::from_section(kind, [0.0; 2]).map_or(Body::Solid, Body::Plane)),
    };
    Ok(Carrier { name, material: &section.material, density: material.and_then(|m| m.density), class, body })
}

/// The name each element is grouped under.
fn names<'a>(model: &'a Model, by: MassBy) -> BTreeMap<u32, &'a str> {
    let tags = model.classification();
    let bodies = tags.elements().iter().filter_map(|(label, t)| Some((*label, t.region.and_then(|r| tags.entity(r))?.body.as_str())));
    match by {
        MassBy::Section => BTreeMap::new(),
        MassBy::Body => bodies.collect(),
        MassBy::Instance => {
            let mut of: BTreeMap<&str, &str> = BTreeMap::new();
            for i in model.instances() {
                for b in &i.bodies {
                    of.entry(b).or_insert(if i.path.is_empty() { &i.id } else { &i.path });
                }
            }
            bodies.filter_map(|(label, body)| Some((label, *of.get(body)?))).collect()
        }
    }
}

/// The mass, centre and inertia of a model from its mesh, sections and densities, with no step and
/// no elastic constants. Elements that cannot be counted (no section, no density) are named in the
/// result and left out of the sum ([`ModelMass::is_complete`]).
///
/// An element the solver could not integrate either (turned inside out, degenerate) is an error.
pub fn model_mass(model: &Model, by: Option<MassBy>, mass: MassKind) -> Result<ModelMass> {
    fieldcraft_model::progress::check()?;
    let sections: Vec<Carrier<'_>> = model.sections().iter().map(|(name, s)| carrier(name, s, model.material(&s.material))).collect::<Result<_>>()?;
    let revolves = model.sections().values().any(|s| s.kind.extent() == Some(Extent::Revolved));
    let planar = model.sections().values().any(|s| s.kind.extent().is_some());
    if revolves {
        let refused = model.sections().values().find_map(|s| match s.kind {
            SectionKind::Rod { .. } => Some("trusses"),
            SectionKind::Beam { .. } => Some("beams"),
            _ => None,
        });
        if let Some(what) = refused.or_else(|| (!model.masses().is_empty()).then_some("point masses")) {
            return Err(Error::NotSupported(format!("{what} in axisymmetric models")));
        }
    }
    let mut out = ModelMass::default();
    // Each element once, in the first section by name that has it.
    let mut owner: BTreeMap<u32, usize> = BTreeMap::new();
    let mut twice = BTreeSet::new();
    for (i, section) in model.sections().values().enumerate() {
        for label in model.resolve_set_partial(&section.set).unwrap_or_default().elements {
            if *owner.entry(label).or_insert(i) != i {
                twice.insert(label);
            }
        }
    }
    out.in_two_sections = twice.into_iter().collect();
    let fluid = model.fluid_cells();
    out.without_section = model.elements().keys().filter(|l| !owner.contains_key(l) && !fluid.contains(l)).copied().collect();
    out.fluid_cells = fluid.iter().filter(|l| !owner.contains_key(l)).count();
    out.elements = owner.len();

    // In the order of a solver mesh, so the sums are its sums.
    let mut items: Vec<(Class, u32, &Carrier<'_>)> = owner.iter().filter_map(|(l, i)| sections.get(*i).map(|c| (c.class, *l, c))).collect();
    items.sort_by_key(|(class, label, _)| (*class, *label));
    let named = by.map(|by| names(model, by));
    let mut groups: BTreeMap<Option<&str>, ElementGroup> = BTreeMap::new();
    let compute = |i: usize| {
        let (_, label, carrier) = items.get(i).ok_or_else(index)?;
        let e = model.element(*label).ok_or_else(|| Error::Invalid(format!("element {label} is missing")))?;
        let xyz: Vec<Vec3> = e
            .nodes
            .iter()
            .map(|n| model.node(*n).map(|n| n.xyz).ok_or_else(|| Error::Invalid(format!("element {label}: node {n} is missing"))))
            .collect::<Result<_>>()?;
        let body = match carrier.body {
            Body::Structural(Section::Beam { section, orientation }) => {
                Body::Structural(Section::Beam { section, orientation: model.beam_orientation(*label).unwrap_or(orientation) })
            }
            body => body,
        };
        element(e.kind, &xyz, &body, mass).map_err(|err| Error::element(*label, err))
    };
    in_order(items.len(), compute, |i, part| {
        let Some((_, label, carrier)) = items.get(i) else { return };
        let weighed = carrier.density.map(|rho| part.times(rho));
        out.volume += part.mass;
        match &weighed {
            Some(m) => out.total.add(m),
            None => out.without_density.entry(carrier.material.to_string()).or_default().push(*label),
        }
        if let Some(named) = &named {
            let name = if by == Some(MassBy::Section) { Some(carrier.name) } else { named.get(label).copied() };
            let group = groups.entry(name).or_default();
            group.elements += 1;
            group.volume += part.mass;
            match &weighed {
                Some(m) => group.mass.add(m),
                None => group.without_density += 1,
            }
        }
    })?;
    for labels in out.without_density.values_mut() {
        labels.sort_unstable();
    }

    let translations = translation_kinds(planar, false);
    let mut copies = 0usize;
    for (name, m) in model.masses() {
        let at: Vec<Vec3> = match &m.target {
            Target::ReferencePoint(p) => model.reference_point(p).map(|p| p.xyz).into_iter().collect(),
            Target::Set(s) => model.resolve_set_partial(s).unwrap_or_default().nodes.iter().filter_map(|n| model.node(*n).map(|n| n.xyz)).collect(),
        };
        copies = copies.saturating_add(at.len());
        if copies > fieldcraft_model::discrete::MAX_DISCRETE {
            return Err(Error::Limit(format!("more than {} copies of point masses", fieldcraft_model::discrete::MAX_DISCRETE)));
        }
        let axis = m.mass.map_or([0.0; 3], fieldcraft_model::Mass::components);
        let inertia = fieldcraft_model::discrete::inertia_matrix(m.inertia.unwrap_or_default());
        let mut sum = RigidMass::default();
        for at in &at {
            let one = point(*at, axis, inertia, translations);
            sum.add(&one);
            out.total.add(&one);
        }
        out.points.push(PointMasses { name: name.clone(), nodes: at.len(), mass: finite(sum)? });
    }
    let unnamed = groups.remove(&None);
    let named = groups.into_iter().map(|(name, g)| ElementGroup { name: name.map(str::to_string), ..g });
    out.groups = named.chain(unnamed).collect();
    if !out.volume.is_finite() {
        return Err(Error::Invalid("the volume of the model is not finite".into()));
    }
    out.total = finite(out.total)?;
    Ok(out)
}
