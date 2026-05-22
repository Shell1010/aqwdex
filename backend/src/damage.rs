use std::str::FromStr;

use crate::{error::BackendError, player::SecondaryStats};
use serde::{Serialize, Deserialize};


#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct Weapon {
    pub range: f32,
    pub dps: f32,
    pub boost: WeaponBoost
}

impl Default for Weapon {
    fn default() -> Self {
        Self {
            range: 1.0,
            dps: 85.0,
            boost: WeaponBoost::default(),
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
#[allow(nonstandard_style)]
pub enum DamageSource {
    #[default] AP1,
    SP1,
    AP2,
    SP2,
    APSP1,
    APSP2,
    cHPm,
    cMPm,
    intHP,
    intMP,
}


impl DamageSource {
    pub fn compute(&self, weapon: &Weapon, stat: &SecondaryStats) -> f32 {
        match self {
            DamageSource::AP1 => weapon.dps + (0.1 * stat.attack_power),
            DamageSource::AP2 => 2.0 * DamageSource::AP1.compute(weapon, stat) * weapon.range,
            DamageSource::SP1 => weapon.dps + (0.1 * stat.spell_power),
            DamageSource::SP2 => 2.0 * DamageSource::SP1.compute(weapon, stat) * weapon.range,
            DamageSource::APSP1 => weapon.dps + (0.1 * stat.attack_power) + (0.1 * stat.spell_power),
            DamageSource::APSP2 => 2.0 * DamageSource::APSP1.compute(weapon, stat) * weapon.range,
            DamageSource::cHPm => stat.hp as f32,
            DamageSource::cMPm => stat.mp as f32,
            DamageSource::intHP => stat.current_hp as f32,
            DamageSource::intMP => stat.current_mp as f32,
        }
    }
}
impl FromStr for DamageSource {
    type Err = BackendError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s
            .replace(' ', "")
            .replace("_", "")
            .replace("-", "");

        match normalized.as_str() {
            "AP1" => Ok(DamageSource::AP1),
            "AP2" => Ok(DamageSource::AP2),
            "SP1" => Ok(DamageSource::SP1),
            "SP2" => Ok(DamageSource::SP2),
            "APSP1" => Ok(DamageSource::APSP1),
            "APSP2" => Ok(DamageSource::APSP2),
            "cHPm" => Ok(DamageSource::cHPm),
            "cMPm" => Ok(DamageSource::cMPm),
            "intHP" => Ok(DamageSource::intHP),
            "intMP" => Ok(DamageSource::intMP),
            _ => Err(BackendError::InvalidDamageSource(normalized)),
        }
    }
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum WeaponBoost {
    Boost15,
    Boost30,
    Boost51,
    Boost51x30,
    Boost51x40,
    #[default] Boost51x50,
    Boost35x75,
    Custom(f32)
}

impl FromStr for WeaponBoost {
    type Err = BackendError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {

        match s {
            "15" => Ok(WeaponBoost::Boost15),
            "30" => Ok(WeaponBoost::Boost30),
            "51" => Ok(WeaponBoost::Boost51),
            "51x30" => Ok(WeaponBoost::Boost51x30),
            "51x40" => Ok(WeaponBoost::Boost51x40),
            "51x50" => Ok(WeaponBoost::Boost51x50),
            "35x75" => Ok(WeaponBoost::Boost35x75),
            _ => {
                match s.parse::<f32>() {
                    Ok(v) => Ok(WeaponBoost::Custom(1.0 + (v / 100.0))),
                    Err(e) => Err(BackendError::InvalidWeaponBoost(format!("Error: {e} ")))
                }


            }
        }
    }
}
impl WeaponBoost {
    pub fn multiplier(&self) -> f32 {
        match self {
            WeaponBoost::Boost15 => 1.15,
            WeaponBoost::Boost30 => 1.30,
            WeaponBoost::Boost51 => 1.51,
            WeaponBoost::Boost51x30 => 1.51 * 1.3,
            WeaponBoost::Boost51x40 => 1.51 * 1.4,
            WeaponBoost::Boost51x50 => 1.51 * 1.5,
            WeaponBoost::Boost35x75 => 1.35 * 1.75,
            WeaponBoost::Custom(x) => *x,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Type {
    #[default] Physical,
    Magical,
    TrueDamage,
    DamageOverTime,
}

impl FromStr for Type {
    type Err = BackendError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Physical" => Ok(Type::Physical),
            "Magical" => Ok(Type::Magical),
            "TrueDamage" => Ok(Type::TrueDamage),
            "DamageOverTime" => Ok(Type::DamageOverTime),
            e => Err(BackendError::InvalidDamageType(format!("Error: {e} ")))
        }
    }
}


impl Type {
    pub fn self_modifiers(&self, stat: &SecondaryStats, crit: bool) -> f32 {
        let crit_mod = if crit { stat.crit_mod } else { 100.0 };

        match self {
            Type::Physical => { println!("{} --- {} --- {}", (stat.all_out / 100.0), (stat.phy_out / 100.0), (crit_mod / 100.0)); (stat.all_out / 100.0) * (stat.phy_out / 100.0) * (crit_mod / 100.0) },
            Type::Magical => (stat.all_out / 100.0) * (stat.mag_out / 100.0) * (crit_mod / 100.0),
            Type::TrueDamage => 1.0 * (crit_mod / 100.0),
            // This isn't proper I'm just lazy
            // To do this properly will need to determine certain secondary stats as Static and Dynamic
            // All Out being a weird exception where it is both Static and Dynamic in the case of DoTs
            // Generally only place where there are Static/Dynamic differences are DoTs
            // For chrono2 function, DoTs only take in Static stats and not any Dynamic stats in calculation
            Type::DamageOverTime => (stat.all_out / 100.0).powi(2) * (stat.mag_out / 100.0) * (stat.dot_out / 100.0)
        }
    }

}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub enum Target {
    Yourself,
    Enemy,
    Friendly
}

impl FromStr for Target {
    type Err = BackendError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Self" => Ok(Target::Yourself),
            "Friendly" => Ok(Target::Friendly),
            "Enemy" => Ok(Target::Enemy),
            e => Err(BackendError::InvalidTargetType(format!("Error: {e} ")))
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub enum ForceResult {
    Hit,
    Crit,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct HpBack {
    pub func: DamageSource,
    pub coef: f32
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct Properties {
    pub force_result: Option<ForceResult>,
    pub add_crit: Option<f32>,
    pub mana_back: Option<u32>,
    pub hp_back: Option<HpBack>,
    pub stacking: Option<StackingFunction>
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub enum StackingFormula {
    Weird,
    Normal
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct StackingFunction {
    pub stack_limit: u32,
    pub stacks: u32,
    pub target: usize,
    pub formula: StackingFormula
}



#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub struct Skill {
    pub damage: f32,
    pub dsrc: DamageSource,
    pub damage_type: Type,
    pub cd: u32,
    pub mp: u32,
    pub target: Target,
    pub properties: Properties
}

impl Skill {
    pub fn compute(&self, weapon: &Weapon, secondary: &SecondaryStats, crit: bool) -> f32 {
        let mut crit = crit;
        if let Some(val) = &self.properties.force_result && val == &ForceResult::Crit {
            crit = true;
        }
    
        let mut stacking_mod = 1.0;
        if let Some(stacking) = &self.properties.stacking {
            match stacking.formula {
                StackingFormula::Weird => {
                    stacking_mod = (stacking.stacks as f32).clamp(0.0, stacking.stack_limit as f32) / 2.0;
                }
                StackingFormula::Normal => {
                    stacking_mod = ((stacking.stacks as f32).clamp(0.0, stacking.stack_limit as f32) / 2.0) + 1.0;
                }
            }
        }
        
        let type_final_modifier = &self.damage_type.self_modifiers(secondary, crit);
        let dsrc_value = &self.dsrc.compute(weapon, secondary);
        println!("{} --- {} --- {}", dsrc_value, type_final_modifier, weapon.boost.multiplier());
        dsrc_value * type_final_modifier * weapon.boost.multiplier() * self.damage * stacking_mod
    }
}

impl Default for Skill {
    fn default() -> Self {
        Skill {
            damage: 1.0,
            dsrc: DamageSource::AP1,
            damage_type: Type::Physical,
            cd: 2000,
            mp: 10,
            target: Target::Enemy,
            properties: Properties {
                stacking: None,
                force_result: None,
                add_crit: None,
                mana_back: None,
                hp_back: None,
            },
        }
    }
}



#[test]
fn test_skill_compute() {
    let skill = Skill {
        damage: 1.1,
        dsrc: DamageSource::AP2,
        damage_type: Type::Physical,
        cd: 1000,
        mp: 0,
        target: Target::Enemy,
        properties: Properties { force_result: None, add_crit: None, mana_back: None, hp_back: None, stacking: None }
        
    };
    let weapon = Weapon::default();
    let secondary = SecondaryStats {
        phy_out: 100.0,
        phy_in: 100.0,
        mag_out: 138.35,
        mag_in: 100.0 - 38.35,
        all_in: 100.0,
        all_out: 120.0,
        heal_in: 100.0,
        heal_out: 100.0,
        dot_in: 100.0,
        dot_out: 100.0,
        crit_chance: 56.44,
        attack_power: 1156.0,
        spell_power: 798.0,
        mana_consumption: 100.0,
        current_hp: 2310,
        hp: 2310,
        current_mp: 100,
        dodge: 23.87,
        haste: 32.72,
        mp: 100,
        hit_chance: 118.63,
        crit_mod: 323.97,
    };
    let crit = false;
    // 1202 (3894 crit)
    let result = skill.compute(&weapon, &secondary, crit);
    println!("RESULT OF DMG: {}", result );
    assert!(result > 0.0);
}
