//! The mass of the model from its mesh, sections and densities, before any solve
//! ([`fieldcraft_solver::model_mass`]).

use fieldcraft_model::first_few;
use fieldcraft_solver::{MassBy, MassKind, ModelMass, RigidMass, model_mass};
use serde_json::{Map, Value, json};

use super::solve::CANCELLED;
use super::{listed, opt, req};
use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, Result, Session};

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
    let expected = p.get("expected").map(|_| req::<Expected>(p, "expected")).transpose()?;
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
        let group = |g: &fieldcraft_solver::ElementGroup| {
            let mut row = body(&g.mass, about);
            row.insert("name".into(), json!(g.name));
            row.insert("volume".into(), json!(g.volume));
            row.insert("elements".into(), json!(g.elements));
            row.insert("without_density".into(), json!(g.without_density));
            Value::Object(row)
        };
        out.insert("groups".into(), m.groups.iter().map(group).collect());
    }
    let point = |p: &fieldcraft_solver::PointMasses| {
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
