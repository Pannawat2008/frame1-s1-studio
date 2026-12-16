use crate::profile;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialId {
    Al6063T5,
    Al6063T6,
    Al6061T6,
    Petg,
    Pa12Cf,
}

impl Default for MaterialId {
    fn default() -> Self {
        Self::Al6063T5
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportCondition {
    Cantilever,
    SimplySupported,
    FixedFixed,
}

impl Default for SupportCondition {
    fn default() -> Self {
        Self::SimplySupported
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialSpec {
    pub id: MaterialId,
    pub label: String,
    pub density_kg_m3: f64,
    pub youngs_modulus_gpa: f64,
    pub yield_strength_mpa: f64,
}

pub fn material_spec(id: MaterialId) -> MaterialSpec {
    match id {
        MaterialId::Al6063T5 => MaterialSpec {
            id,
            label: "Aluminum 6063-T5 (Standard Extrusion)".to_string(),
            density_kg_m3: 2700.0,
            youngs_modulus_gpa: 68.9,
            yield_strength_mpa: 145.0,
        },
        MaterialId::Al6063T6 => MaterialSpec {
            id,
            label: "Aluminum 6063-T6 (High-Strength Extrusion)".to_string(),
            density_kg_m3: 2700.0,
            youngs_modulus_gpa: 68.9,
            yield_strength_mpa: 214.0,
        },
        MaterialId::Al6061T6 => MaterialSpec {
            id,
            label: "Aluminum 6061-T6 (Structural Alloy)".to_string(),
            density_kg_m3: 2700.0,
            youngs_modulus_gpa: 68.9,
            yield_strength_mpa: 276.0,
        },
        MaterialId::Petg => MaterialSpec {
            id,
            label: "PETG (100% Solid 3D Print)".to_string(),
            density_kg_m3: 1270.0,
            youngs_modulus_gpa: 2.1,
            yield_strength_mpa: 50.0,
        },
        MaterialId::Pa12Cf => MaterialSpec {
            id,
            label: "PA12-CF (Carbon-Filled Nylon)".to_string(),
            density_kg_m3: 1200.0,
            youngs_modulus_gpa: 6.5,
            yield_strength_mpa: 75.0,
        },
    }
}

pub fn all_materials() -> Vec<MaterialSpec> {
    vec![
        material_spec(MaterialId::Al6063T5),
        material_spec(MaterialId::Al6063T6),
        material_spec(MaterialId::Al6061T6),
        material_spec(MaterialId::Petg),
        material_spec(MaterialId::Pa12Cf),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamAnalysis {
    pub material: MaterialSpec,
    pub support: SupportCondition,
    pub span_mm: f64,
    pub load_n: f64,
    pub beam_mass_kg: f64,
    pub linear_mass_kg_m: f64,
    pub axial_rigidity_ea_kn: f64,
    pub flexural_rigidity_ei_nm2: f64,
    pub yield_moment_nm: f64,
    pub max_deflection_mm: f64,
    pub max_bending_stress_mpa: f64,
    pub safety_factor: f64,
    pub yield_load_n: f64,
    pub euler_buckling_pinned_n: f64,
    pub method_note: String,
}

/// Analytical Euler-Bernoulli structural baseline derived from exact OCCT section properties.
pub fn analyze_beam(
    span_mm: f64,
    load_n: f64,
    material_id: MaterialId,
    support: SupportCondition,
) -> BeamAnalysis {
    let mat = material_spec(material_id);
    let span_m = (span_mm.max(10.0)) * 1e-3;
    let a_m2 = profile::AREA_MM2 * 1e-6;
    let i_m4 = profile::IXX_MM4 * 1e-12;
    let w_m3 = profile::WXX_MM3 * 1e-9;
    let e_pa = mat.youngs_modulus_gpa * 1e9;
    let sy_pa = mat.yield_strength_mpa * 1e6;

    let linear_mass_kg_m = mat.density_kg_m3 * a_m2;
    let beam_mass_kg = linear_mass_kg_m * span_m;
    let axial_rigidity_ea_kn = (e_pa * a_m2) / 1e3;
    let flexural_rigidity_ei_nm2 = e_pa * i_m4;
    let yield_moment_nm = sy_pa * w_m3;

    let (delta_m, m_max_nm) = match support {
        SupportCondition::Cantilever => (
            (load_n * span_m.powi(3)) / (3.0 * flexural_rigidity_ei_nm2),
            load_n * span_m,
        ),
        SupportCondition::SimplySupported => (
            (load_n * span_m.powi(3)) / (48.0 * flexural_rigidity_ei_nm2),
            load_n * span_m / 4.0,
        ),
        SupportCondition::FixedFixed => (
            (load_n * span_m.powi(3)) / (192.0 * flexural_rigidity_ei_nm2),
            load_n * span_m / 8.0,
        ),
    };

    let max_deflection_mm = delta_m * 1e3;
    let max_bending_stress_mpa = (m_max_nm / w_m3) / 1e6;
    let safety_factor = if max_bending_stress_mpa > 1e-9 {
        mat.yield_strength_mpa / max_bending_stress_mpa
    } else {
        999.0
    };
    let yield_load_n = match support {
        SupportCondition::Cantilever => yield_moment_nm / span_m,
        SupportCondition::SimplySupported => 4.0 * yield_moment_nm / span_m,
        SupportCondition::FixedFixed => 8.0 * yield_moment_nm / span_m,
    };
    let euler_buckling_pinned_n =
        (std::f64::consts::PI.powi(2) * flexural_rigidity_ei_nm2) / span_m.powi(2);

    BeamAnalysis {
        material: mat,
        support,
        span_mm: span_mm.max(10.0),
        load_n,
        beam_mass_kg,
        linear_mass_kg_m,
        axial_rigidity_ea_kn,
        flexural_rigidity_ei_nm2,
        yield_moment_nm,
        max_deflection_mm,
        max_bending_stress_mpa,
        safety_factor,
        yield_load_n,
        euler_buckling_pinned_n,
        method_note: "Analytical Euler-Bernoulli baseline from OCCT section constants (not FEA).".to_string(),
    }
}
