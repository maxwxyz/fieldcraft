//! The mass of the model from its mesh, sections and densities, before any solve
//! ([`fieldcraft_solver::model_mass`]).

use std::collections::BTreeMap;

use fieldcraft_geometry::Design;
use fieldcraft_model::first_few;
use fieldcraft_model::units::Quantity;
use fieldcraft_solver::{ElementGroup, MassBy, MassKind, ModelMass, PointMasses, RigidMass, model_mass};
use serde_json::{Map, Value, json};

use super::solve::CANCELLED;
use super::{listed, opt};
use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, Result, Session, units};

pub const MASS: CommandSpec = CommandSpec {
    id: "model.mass",
    label: "Mass Properties",
    params: r#"{"by"?: "section|body|instance", "about"?: [x, y, z], "expected"?: {"mass": 1.5, "tolerance": 0.01}, "mass"?: "consistent|lumped"} — mass, volume, centre of mass and inertia of the meshed model from its sections and densities; needs no step and no solution, changes nothing. An inertia tensor is [Ixx, Iyy, Izz, Ixy, Ixz, Iyz] about the centre of mass (`inertia_about`: about the point `about`), its products as tensor components, Ixy = −∫ x y dm, as in model.mass.create; `principal_inertia` are its principal moments, smallest first, about the unit vectors `principal_axes`. `by` adds the same for each section, body or part instance. Elements without a density or a section are named and left out of the sums (`complete` is then false). `expected`: a mass to compare with; `agrees` when the model is complete and its mass is within the fraction `tolerance` of it. `mass` is the mass matrix, as in solve.frequency, which gives the same mass and centre"#,
    form: Some(super::forms::MODEL_MASS),
    kind: CommandKind::Model,
    requires: &[Requirement::Analysable],
    run,
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    mass: f64,
    tolerance: f64,
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let by = opt::<MassBy>(p, "by")?;
    let about = opt::<[f64; 3]>(p, "about")?;
    let expected = opt::<Expected>(p, "expected")?;
    let kind = opt::<MassKind>(p, "mass")?.unwrap_or_default();
    let m = model_mass(&s.model, by, kind)?;

    let mut out = body(&m.total, about);
    out.insert("volume".into(), json!(m.volume));
    out.insert("elements".into(), json!(m.elements));
    out.insert("complete".into(), json!(m.is_complete()));
    if let Some(about) = about {
        out.insert("about".into(), json!(about));
    }
    if let Some(by) = by {
        out.insert("by".into(), json!(by));
        let group = |g: &ElementGroup| {
            let mut row = body(&g.mass, about);
            row.insert("name".into(), json!(g.name));
            row.insert("volume".into(), json!(g.volume));
            row.insert("elements".into(), json!(g.elements));
            row.insert("without_density".into(), json!(g.without_density));
            Value::Object(row)
        };
        out.insert("groups".into(), m.groups.iter().map(group).collect());
    }
    let point = |p: &PointMasses| {
        let mut row = body(&p.mass, about);
        row.insert("name".into(), json!(p.name));
        row.insert("nodes".into(), json!(p.nodes));
        Value::Object(row)
    };
    out.insert("point_masses".into(), m.points.iter().map(point).collect());
    let materials: Vec<Value> = m.without_density.iter().map(|(name, labels)| json!({"material": name, "elements": listed(labels)})).collect();
    out.insert("without_density".into(), json!(materials));
    out.insert("without_section".into(), listed(&m.without_section));
    if let Some(e) = expected {
        let difference = m.total.mass() - e.mass;
        out.insert(
            "expected".into(),
            json!({
                "mass": e.mass,
                "tolerance": e.tolerance,
                "difference": difference,
                "relative_difference": difference / e.mass,
                "agrees": m.is_complete() && difference.abs() <= e.tolerance * e.mass,
            }),
        );
    }
    let mut warnings = warnings(&m);
    warnings.extend(s.mesh_outdated());
    if let Some(design) = s.design.as_deref() {
        let by_body = if by == Some(MassBy::Body) { m } else { model_mass(&s.model, Some(MassBy::Body), kind)? };
        out.insert("design".into(), beside_design(design, &by_body, &mut warnings)?);
    }
    out.insert("warnings".into(), json!(warnings));
    Ok(Value::Object(out))
}

/// A body's mass, centre and inertia. Products that cancelling left are 0.
fn body(m: &RigidMass, about: Option<[f64; 3]>) -> Map<String, Value> {
    let mut out = Map::new();
    let tensor = |j: [[f64; 3]; 3]| {
        let trace = j[0][0] + j[1][1] + j[2][2];
        let product = |v: f64| if v.abs() <= CANCELLED * trace { 0.0 } else { v };
        json!([j[0][0], j[1][1], j[2][2], product(j[0][1]), product(j[0][2]), product(j[1][2])])
    };
    out.insert("mass".into(), json!(m.mass()));
    out.insert("center_of_mass".into(), json!((m.mass() > 0.0).then(|| m.center())));
    out.insert("inertia".into(), tensor(m.inertia_about(m.center())));
    if let Some(p) = m.principal() {
        out.insert("principal_inertia".into(), json!(p.moments));
        out.insert("principal_axes".into(), json!(p.axes));
    }
    if let Some(about) = about {
        out.insert("inertia_about".into(), tensor(m.inertia_about(about)));
    }
    out
}

/// A solid's volume and, where its density is known, its mass and centre.
#[derive(Clone, Copy)]
struct Solid {
    volume: f64,
    mass: Option<f64>,
    center: Option<[f64; 3]>,
}

impl Solid {
    /// `parts` as one; it has no mass or centre when one of them has none.
    fn of(parts: &[Solid]) -> Solid {
        let mass = parts.iter().map(|p| p.mass).sum::<Option<f64>>().filter(|m| *m > 0.0);
        let moment = |k: usize| parts.iter().map(|p| Some(p.mass? * p.center?.get(k)?)).sum::<Option<f64>>();
        let center = mass.and_then(|m| Some([moment(0)? / m, moment(1)? / m, moment(2)? / m]));
        Solid { volume: parts.iter().fold(0.0, |v, p| v + p.volume), mass, center }
    }

    /// Of the design, with its `mesh` beside it: the differences are the mesh's from it.
    fn beside(&self, mesh: &Solid) -> Value {
        let relative = |a: f64, b: f64| (b > 0.0).then(|| a / b - 1.0);
        let distance = self.center.zip(mesh.center).map(|(a, b)| (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum::<f64>().sqrt());
        json!({
            "volume": self.volume,
            "mass": self.mass,
            "center_of_mass": self.center,
            "mesh_volume": mesh.volume,
            "mesh_mass": mesh.mass,
            "mesh_center_of_mass": mesh.center,
            "volume_difference": relative(mesh.volume, self.volume),
            "mass_difference": mesh.mass.zip(self.mass).and_then(|(a, b)| relative(a, b)),
            "center_distance": distance,
        })
    }
}

/// The solid bodies of the open design beside their meshes, one by one and together. A body's
/// mass is its volume times the density of its elements (their mean, where they have several).
fn beside_design(design: &Design, m: &ModelMass, warnings: &mut Vec<String>) -> Result<Value> {
    let meshed: BTreeMap<&str, &ElementGroup> = m.groups.iter().filter_map(|g| Some((g.name.as_deref()?, g))).collect();
    let (mut bodies, mut solids, mut meshes, mut without_mesh) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for body in &design.bodies {
        fieldcraft_model::progress::check()?;
        let measure = match body.measure() {
            Ok(m) => m,
            Err(e) => {
                warnings.push(format!("body `{}` of the design cannot be measured: {e}", body.name));
                continue;
            }
        };
        let volume = units::geometry().to_si(Quantity::Volume, measure.volume).unwrap_or(f64::NAN);
        // A surface body has none.
        if !(volume.is_finite() && volume > 0.0) {
            continue;
        }
        let Some(group) = meshed.get(body.name.as_str()) else {
            without_mesh.push(body.name.as_str());
            continue;
        };
        let density = (group.without_density == 0 && group.volume > 0.0).then(|| group.mass.mass() / group.volume);
        let solid = Solid { volume, mass: density.map(|d| d * volume), center: Some(units::geometry_point(measure.centroid)) };
        let mesh = Solid { volume: group.volume, mass: density.map(|_| group.mass.mass()), center: density.map(|_| group.mass.center()) };
        let mut row = solid.beside(&mesh);
        row["name"] = json!(body.name);
        bodies.push(row);
        solids.push(solid);
        meshes.push(mesh);
    }
    let mut out = Solid::of(&solids).beside(&Solid::of(&meshes));
    out["bodies"] = json!(bodies);
    out["without_mesh"] = json!(without_mesh);
    Ok(out)
}

/// What the sums leave out, or count in one way of several.
fn warnings(m: &ModelMass) -> Vec<String> {
    let labels = |l: &[u32]| first_few(l.iter().map(u32::to_string));
    let mut out: Vec<String> = m
        .without_density
        .iter()
        .map(|(name, l)| format!("material `{name}` has no density: the mass of its {} elements ({}) is not in the sum", l.len(), labels(l)))
        .collect();
    if !m.without_section.is_empty() {
        let l = &m.without_section;
        out.push(format!("{} elements have no section ({}): their mass is not in the sum", l.len(), labels(l)));
    }
    if !m.in_two_sections.is_empty() {
        let l = &m.in_two_sections;
        out.push(format!("{} elements are in more than one section ({}): each is counted once, in the first by name", l.len(), labels(l)));
    }
    if m.fluid_cells > 0 {
        out.push(format!("{} cells of fluid regions are not structure and are not counted", m.fluid_cells));
    }
    out
}

#[cfg(test)]
mod tests;
