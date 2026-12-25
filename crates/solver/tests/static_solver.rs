//! Linear static steps solved one after another with [`StaticSolver`], which keeps the mesh, the
//! stiffness and the factor of the step before: every result is the one [`solve_static`] gives
//! for the step alone, bit for bit, on any number of threads, and steps that hold the same
//! degrees of freedom are solved with one factorization.

mod common;

use common::*;
use fieldcraft_model::{
    BoundaryCondition, CouplingKind, CyclicSymmetry, Directional, Distribution, Elastic, ElementKind, Load, Material, Model, Procedure, Section,
    SectionKind, Set, Step, Symmetry, Target, Thermal, Tie,
};
use fieldcraft_solver::{Limits, StaticSolver, solve_static};

fn set(name: &str) -> Target {
    Target::Set(name.into())
}

fn force(target: Target, vector: [f64; 3]) -> Load {
    Load::Force { target, vector, distribution: Distribution::Total }
}

/// A step `name` under defined boundary conditions and new loads. The empty step a grid comes with
/// goes.
fn step(m: &mut Model, name: &str, procedure: Procedure, held: &[&str], loads: &[Load]) {
    if m.step("Step").is_some() {
        m.remove_step("Step").unwrap();
    }
    let mut s = Step::new(name, procedure);
    s.boundary_conditions = held.iter().map(|b| (*b).to_string()).collect();
    for (i, load) in loads.iter().enumerate() {
        let load_name = format!("{name}-{i}");
        m.add_load(&load_name, load.clone()).unwrap();
        s.loads.insert(load_name);
    }
    m.add_step(s, None).unwrap();
}

/// Solve `steps` in turn with one solver on 1, 2 and 7 threads: the same results and messages as
/// each step alone (only those in `refused` have a message), with `factorizations` matrices
/// factorized. `Debug` writes the shortest digits that give a number back and the sign of a zero,
/// so equal text is equal bits.
fn same_as_alone(m: &Model, limits: &Limits, steps: &[&str], refused: &[&str], factorizations: usize) {
    let text = |r: fieldcraft_solver::Result<fieldcraft_solver::StaticResult>| match r {
        Ok(r) => format!("{r:?}"),
        Err(e) => format!("error: {e}"),
    };
    let alone: Vec<String> = steps.iter().map(|s| fieldcraft_parallel::with_threads(1, || text(solve_static(m, Some(s), limits)))).collect();
    for threads in [1, 2, 7] {
        let mut solver = StaticSolver::new(limits);
        for (s, alone) in steps.iter().zip(&alone) {
            let together = fieldcraft_parallel::with_threads(threads, || text(solver.solve(m, Some(s))));
            if refused.contains(s) || together.starts_with("error") {
                assert_eq!((together.starts_with("error"), &together), (refused.contains(s), alone), "step {s}");
            }
            assert!(together == *alone, "step {s} on {threads} threads differs from the step alone");
        }
        assert_eq!(solver.factorizations(), factorizations, "{steps:?} on {threads} threads");
    }
}

/// A bar of quadratic bricks with a coupled point at its end, and the supports the steps choose
/// from: clamps at different places, clamps that move, and a round support with and without a
/// radial value.
fn bar() -> Model {
    let mut g = grid([6, 3, 3], ElementKind::Hex20, |q| [6.0 * q[0], q[1], 1.5 * q[2]]);
    let elastic = iso(1000.0, 0.3);
    g.define(elastic.clone(), Some(1.0), full(), Procedure::Static {});
    let thermal =
        Thermal { conductivity: Some(Directional::Isotropic(3.0)), expansion: Some(Directional::Isotropic(1e-4)), ..Thermal::default() };
    let material = Material { elastic: Some(elastic), density: Some(1.0), thermal: Some(thermal), ..Material::default() };
    g.model.replace_material("Mat", material).unwrap();
    g.node_set("base", |q| near(q[0], 0.0));
    g.node_set("tip", |q| near(q[0], 1.0));
    g.face_set("top", |q| near(q[2], 1.0));
    g.face_set("side", |q| near(q[1], 0.0));
    g.couple("RP", [6.5, 0.5, 0.75], CouplingKind::Distributing, &[1, 2, 3, 4, 5, 6], |q| near(q[0], 1.0));
    let m = &mut g.model;
    let moved = |target: Target, values| BoundaryCondition::Displacement { target, values };
    let round = |radial| BoundaryCondition::Cylindrical {
        target: set("base"),
        origin: [0.0, 0.5, 0.75],
        axis: [1.0, 0.0, 0.0],
        radial: Some(radial),
        axial: Some(0.0),
        tangential: Some(0.0),
    };
    for (name, bc) in [
        ("clamp", BoundaryCondition::Fixed { target: set("base") }),
        ("shift", moved(set("base"), [Some(1e-3), Some(-2e-3), Some(0.0), None, None, None])),
        ("point", moved(Target::ReferencePoint("RP".into()), [None, Some(0.0), None, None, None, None])),
        ("point-moved", moved(Target::ReferencePoint("RP".into()), [None, Some(5e-3), None, None, None, None])),
        ("wall", BoundaryCondition::Frictionless { target: set("side") }),
        ("round", round(0.0)),
        ("round-grown", round(1e-3)),
        ("cold", BoundaryCondition::Temperature { target: set("base"), value: 10.0 }),
        ("hot", BoundaryCondition::Temperature { target: set("tip"), value: 60.0 }),
    ] {
        m.add_boundary_condition(name, bc).unwrap();
    }
    let rp = || Target::ReferencePoint("RP".into());
    let press = |p: f64| Load::Pressure { set: "top".into(), magnitude: p };
    let still = || Procedure::Static {};
    step(m, "Pull", still(), &["clamp"], &[force(rp(), [3.0, 0.0, 0.0])]);
    step(m, "Press", still(), &["clamp"], &[press(0.4), Load::Gravity { acceleration: [0.0, 0.0, -9.81], set: None }]);
    step(m, "Shift", still(), &["shift"], &[]);
    step(m, "Warm", still(), &["clamp"], &[Load::Temperature { target: set("top"), value: 40.0 }]);
    step(m, "Heated", Procedure::CoupledTemperatureDisplacement {}, &["clamp", "cold", "hot"], &[press(0.1)]);
    step(m, "Point", still(), &["clamp", "point"], &[press(0.2)]);
    step(m, "PointMoved", still(), &["clamp", "point-moved"], &[press(-0.2)]);
    step(m, "Wall", still(), &["clamp", "wall"], &[force(rp(), [0.0, 0.0, 1.0])]);
    step(m, "Round", still(), &["round"], &[force(rp(), [0.0, 0.0, 1.0])]);
    step(m, "RoundGrown", still(), &["round-grown"], &[force(rp(), [0.0, 1.0, 0.0])]);
    step(m, "Loose", still(), &["wall"], &[force(rp(), [0.0, 0.0, 1.0])]);
    g.model
}

/// Loads, temperatures and prescribed values differ, the held degrees of freedom do not: one
/// factorization, also for a coupled temperature–displacement step.
#[test]
fn steps_that_hold_the_same_degrees_of_freedom_share_a_factorization() {
    same_as_alone(&bar(), &Limits::default(), &["Pull", "Press", "Shift", "Warm", "Heated", "Pull"], &[], 1);
}

/// A coupled point held at a value, a frictionless plane and a round support change which
/// degrees of freedom are free or how the dependent ones follow: a factorization each, shared by
/// the steps that differ in the values alone.
#[test]
fn steps_with_other_supports_are_factorized_again() {
    same_as_alone(&bar(), &Limits::default(), &["Point", "PointMoved", "Wall", "Round", "RoundGrown", "Pull", "Press", "Point"], &[], 5);
}

/// A step that cannot be solved is refused with the message it gives alone, and the steps after
/// it are solved as if it had not been tried.
#[test]
fn a_refused_step_does_not_reach_the_next_one() {
    let m = bar();
    same_as_alone(&m, &Limits::default(), &["Loose", "Pull", "Missing", "Press", "Loose", "Shift"], &["Loose", "Missing"], 2);
    let small = Limits { max_factor_entries: 1000, ..Limits::default() };
    same_as_alone(&m, &small, &["Pull", "Press"], &["Pull", "Press"], 0);
}

/// Two blocks of different meshes glued by a tie, whose secondary nodes are eliminated.
#[test]
fn tied_parts_share_a_factorization() {
    let mut g = grid([3, 3, 2], ElementKind::Hex8, |q| [q[0], q[1], q[2]]);
    g.define(iso(1000.0, 0.3), None, full(), Procedure::Static {});
    g.node_set("base", |q| near(q[2], 0.0));
    g.face_set("under", |q| near(q[2], 1.0));
    let label = |i: u32, j: u32, k: u32| 1000 + 100 * k + 10 * j + i;
    for (i, j, k) in (0..3).flat_map(|k| (0..3).flat_map(move |j| (0..3).map(move |i| (i, j, k)))) {
        g.model.set_node(label(i, j, k), [f64::from(i) / 2.0, f64::from(j) / 2.0, 1.0 + f64::from(k) / 2.0]).unwrap();
    }
    for (i, j, k) in (0..2).flat_map(|k| (0..2).flat_map(move |j| (0..2).map(move |i| (i, j, k)))) {
        let ring = |k| [label(i, j, k), label(i + 1, j, k), label(i + 1, j + 1, k), label(i, j + 1, k)];
        g.model.set_element(1000 + 100 * k + 10 * j + i, ElementKind::Hex8, [ring(k), ring(k + 1)].concat()).unwrap();
    }
    let elements = g.model.elements().keys().copied().collect();
    let m = &mut g.model;
    m.add_set("everything", Set { elements, ..Set::default() }).unwrap();
    let kind = SectionKind::Solid {};
    let section = Section { set: "everything".into(), material: "Mat".into(), kind, formulation: full(), reference_point: None };
    m.remove_section("solid").unwrap();
    m.add_section("solid", section).unwrap();
    let over = (0..2).flat_map(|j| (0..2).map(move |i| fieldcraft_model::ElementFace { element: 1000 + 10 * j + i, face: 1 })).collect();
    m.add_set("over", Set { faces: over, ..Set::default() }).unwrap();
    let head = (0..3).flat_map(|j| (0..3).map(move |i| label(i, j, 2))).collect();
    m.add_set("head", Set { nodes: head, ..Set::default() }).unwrap();
    m.add_tie("glue", Tie::new("over", "under")).unwrap();
    m.add_boundary_condition("clamp", BoundaryCondition::Fixed { target: set("base") }).unwrap();
    m.add_boundary_condition("plane", BoundaryCondition::Symmetry { target: set("head"), plane: Symmetry::Normal([1.0, 1.0, 0.0]) }).unwrap();
    for (name, held, f) in [
        ("X", &["clamp"][..], [1.0, 0.0, 0.0]),
        ("Y", &["clamp"], [0.0, -2.0, 0.0]),
        ("Plane", &["clamp", "plane"], [0.0, 0.0, 1.0]),
        ("PlaneX", &["clamp", "plane"], [1.0, 0.0, 0.0]),
    ] {
        step(m, name, Procedure::Static {}, held, &[force(set("head"), f)]);
    }
    same_as_alone(m, &Limits::default(), &["X", "Y", "Plane", "PlaneX", "X"], &[], 3);
}

/// One sector of a cyclic part: its cut faces are tied to each other.
#[test]
fn a_sector_shares_a_factorization() {
    let mut g = grid([3, 4, 2], ElementKind::Hex8, |q| {
        let angle = std::f64::consts::FRAC_PI_2 * q[1];
        [(1.0 + q[0]) * angle.cos(), (1.0 + q[0]) * angle.sin(), q[2]]
    });
    g.define(iso(1000.0, 0.3), Some(1.0), full(), Procedure::Static {});
    g.node_set("bore", |q| near(q[0], 0.0));
    g.node_set("low", |q| near(q[1], 0.0));
    g.node_set("high", |q| near(q[1], 1.0));
    g.face_set("rim", |q| near(q[0], 1.0));
    let m = &mut g.model;
    let axis = [0.0, 0.0, 1.0];
    let cyclic = CyclicSymmetry { axis_origin: [0.0; 3], axis_direction: axis, sectors: 4, low: "low".into(), high: "high".into(), tolerance: None };
    m.add_cyclic_symmetry("cyc", cyclic).unwrap();
    m.add_boundary_condition("hub", BoundaryCondition::Fixed { target: set("bore") }).unwrap();
    step(m, "Spin", Procedure::Static {}, &["hub"], &[Load::Centrifugal { angular_velocity: 3.0, point: [0.0; 3], axis, set: None }]);
    step(m, "Press", Procedure::Static {}, &["hub"], &[Load::Pressure { set: "rim".into(), magnitude: 2.0 }]);
    same_as_alone(m, &Limits::default(), &["Spin", "Press"], &[], 1);
}

/// Shells and beams with rotations, section forces and a pipe's pressure.
#[test]
fn shells_and_beams_share_a_factorization() {
    let mut m = Model::default();
    let elastic = Elastic::Isotropic { young: 1000.0, poisson: 0.3 };
    m.add_material("Mat", Material { elastic: Some(elastic), ..Material::default() }).unwrap();
    for i in 0..=4u32 {
        for j in 0..=1u32 {
            m.set_node(10 * j + i + 1, [f64::from(i), f64::from(j), 0.0]).unwrap();
        }
        m.set_node(100 + i, [f64::from(i), 3.0, 0.0]).unwrap();
    }
    for i in 0..4u32 {
        m.set_element(i + 1, ElementKind::Quad4, vec![i + 1, i + 2, i + 12, i + 11]).unwrap();
        m.set_element(i + 11, ElementKind::Beam2, vec![100 + i, 101 + i]).unwrap();
    }
    let shell = SectionKind::Shell { thickness: 0.1, offset: 0.0, points: 5 };
    let profile = fieldcraft_model::BeamProfile::Pipe { radius: 0.2, thickness: 0.05 };
    let pipe = SectionKind::Beam { profile, orientation: [0.0, 0.0, 1.0] };
    for (name, elements, kind) in [("plate", vec![1, 2, 3, 4], shell), ("pipe", vec![11, 12, 13, 14], pipe)] {
        m.add_set(name, Set { elements, ..Set::default() }).unwrap();
        let section = Section { set: name.into(), material: "Mat".into(), kind, formulation: full(), reference_point: None };
        m.add_section(name, section).unwrap();
    }
    for (name, nodes) in [("base", vec![1, 11, 100]), ("ends", vec![5, 104])] {
        m.add_set(name, Set { nodes, ..Set::default() }).unwrap();
    }
    m.add_boundary_condition("base", BoundaryCondition::Fixed { target: set("base") }).unwrap();
    let inside = Load::PipePressure { set: "pipe".into(), internal: 2.0, external: 0.0 };
    step(&mut m, "Lift", Procedure::Static {}, &["base"], &[force(set("ends"), [0.2, 0.1, 1e-3]), inside]);
    let turn = Load::Moment { target: set("ends"), vector: [1e-3, 0.0, 2e-3], distribution: Distribution::Total };
    step(&mut m, "Turn", Procedure::Static {}, &["base"], &[turn]);
    same_as_alone(&m, &Limits::default(), &["Lift", "Turn"], &[], 1);
}
