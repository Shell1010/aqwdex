use std::str::FromStr;
use yew::prelude::*;
use crate::app::class_info::class::{ClassSettings, enemy_incoming_modifier};
use crate::app::class_info::passive::{CustomPassive, TargetType, OperationType};
use backend::damage::{DamageSource, Skill, Type, Target, ForceResult, StackingFormula, StackingFunction, HpBack};

#[derive(Properties, PartialEq)]
pub struct SkillProps {
    pub settings: ClassSettings,
    pub on_update_skills: Callback<Vec<(Skill, Vec<CustomPassive>, bool)>>,
}


#[function_component(Skills)]
pub fn skills(props: &SkillProps) -> Html {
    let settings = &props.settings;
    let on_update_parent = props.on_update_skills.clone();
    let skills_list = &settings.skills;

    let primary_options = vec!["Strength", "Intellect", "Endurance", "Dexterity", "Wisdom", "Luck"];
    let secondary_options = vec![
        "Haste", "Crit Chance", "Hit Chance", "Dodge Chance",
        "All Out", "Phy Out", "Mag Out", "Heal Out",
        "All In", "Phy In", "Mag In", "Heal In",
        "DoT In", "DoT Out", "Mana Consumption",
        "Attack Power", "Spell Power", "Crit Modifier"
    ];
    // Stat names that map to EnemySecondaryStats fields via calculate_enemy_changes
    let enemy_options = vec![
        "All In", "Phy In", "Mag In", "DoT In", "Heal In",
        "All Out", "Phy Out", "Mag Out", "DoT Out", "Heal Out",
        "Crit Chance", "Crit Modifier", "Haste", "Dodge",
    ];

    let update_skill_at = {
        let skills_list = skills_list.clone();
        let on_update = on_update_parent.clone();
        Callback::from(move |(idx, new_skill, new_passives, new_crit): (usize, Skill, Vec<CustomPassive>, bool)| {
            let mut new_list = skills_list.clone();
            if let Some(item) = new_list.get_mut(idx) {
                *item = (new_skill, new_passives, new_crit);
                on_update.emit(new_list);
            }
        })
    };


    html! {
            <div class="skill-editor panel-right-section">
                <h3>{"Skill Overrides & Calculations"}</h3>

                <table>
                    <thead>
                        <tr>
                            <th>{"#"}</th>
                            <th>{"Damage"}</th>
                            <th>{"Function"}</th>
                            <th>{"Type"}</th>
                            <th>{"Target"}</th>
                            <th>{"CD (ms)"}</th>
                            <th>{"MP"}</th>
                            <th>{"Crit?"}</th>
                            <th>{"Output"}</th>
                            <th>{"Actions"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        { for skills_list.iter().enumerate().map(|(i, (skill, passives, is_crit))| {
                            let skill = *skill;
                            let passives = passives.clone();
                            let is_crit = *is_crit;
                            let up_cb = update_skill_at.clone();

                            let enemy_mod = enemy_incoming_modifier(&skill.damage_type, &settings.enemy);
                            let res = skill.compute(&settings.weapon, &settings.secondary_stats, is_crit) * enemy_mod;

                            html! {
                                <>
                                    <tr key={format!("skill-{}", i)}>
                                        <td>{ i + 1 }</td>
                                        <td>
                                            <input type="number" class="table-input" value={skill.damage.to_string()}
                                                oninput={
                                                    let s = skill;
                                                    let p = passives.clone();
                                                    let up = up_cb.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        let mut s = s;
                                                        let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse().unwrap_or(0.0);
                                                        s.damage = val;
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    })
                                                }
                                            />
                                        </td>
                                        <td>
                                            <select onchange={
                                                let s = skill;
                                                let p = passives.clone();
                                                let up = up_cb.clone();
                                                Callback::from(move |e: Event| {
                                                    let mut s = s;
                                                    let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                    if let Ok(src) = DamageSource::from_str(&val) {
                                                        s.dsrc = src;
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    }
                                                })
                                            }>
                                                <option value="AP1" selected={skill.dsrc == DamageSource::AP1}>{"AP"}</option>
                                                <option value="SP1" selected={skill.dsrc == DamageSource::SP1}>{"SP"}</option>
                                                <option value="AP2" selected={skill.dsrc == DamageSource::AP2}>{"AP * Range"}</option>
                                                <option value="SP2" selected={skill.dsrc == DamageSource::SP2}>{"SP * Range"}</option>
                                                <option value="APSP1" selected={skill.dsrc == DamageSource::APSP1}>{"AP + SP"}</option>
                                                <option value="APSP2" selected={skill.dsrc == DamageSource::APSP2}>{"AP + SP * Range"}</option>
                                                <option value="cHPm" selected={skill.dsrc == DamageSource::cHPm}>{"Max HP"}</option>
                                                <option value="intHP" selected={skill.dsrc == DamageSource::intHP}>{"Current HP"}</option>
                                                <option value="intMP" selected={skill.dsrc == DamageSource::intMP}>{"Current MP"}</option>
                                            </select>
                                        </td>
                                        <td>
                                            <select onchange={
                                                let s = skill;
                                                let p = passives.clone();
                                                let up = up_cb.clone();
                                                Callback::from(move |e: Event| {
                                                    let mut s = s;
                                                    let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                    if let Ok(t) = Type::from_str(&val) {
                                                        s.damage_type = t;
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    }
                                                })
                                            }>
                                                <option value="Physical" selected={skill.damage_type == Type::Physical}>{"Physical"}</option>
                                                <option value="Magical" selected={skill.damage_type == Type::Magical}>{"Magical"}</option>
                                                <option value="TrueDamage" selected={skill.damage_type == Type::TrueDamage}>{"True"}</option>
                                                <option value="DamageOverTime" selected={skill.damage_type == Type::DamageOverTime}>{"DoT"}</option>
                                            </select>
                                        </td>
                                        <td>
                                            <select onchange={
                                                let s = skill;
                                                let p = passives.clone();
                                                let up = up_cb.clone();
                                                Callback::from(move |e: Event| {
                                                    let mut s = s;
                                                    let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                    if let Ok(t) = Target::from_str(&val) {
                                                        s.target = t;
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    }
                                                })
                                            }>
                                                <option value="Self" selected={skill.target == Target::Yourself}>{"Self"}</option>
                                                <option value="Enemy" selected={skill.target == Target::Enemy}>{"Enemy"}</option>
                                                <option value="Friendly" selected={skill.target == Target::Friendly}>{"Friendly"}</option>
                                            </select>
                                        </td>
                                        <td>
                                            <input type="number" class="table-input" value={skill.cd.to_string()}
                                                oninput={
                                                    let s = skill;
                                                    let p = passives.clone();
                                                    let up = up_cb.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        let mut s = s;
                                                        s.cd = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse().unwrap_or(0);
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    })
                                                }
                                            />
                                        </td>
                                        <td>
                                            <input type="number" class="table-input" value={skill.mp.to_string()}
                                                oninput={
                                                    let s = skill;
                                                    let p = passives.clone();
                                                    let up = up_cb.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        let mut s = s;
                                                        s.mp = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse().unwrap_or(0);
                                                        up.emit((i, s, p.clone(), is_crit));
                                                    })
                                                }
                                            />
                                        </td>

                                        <td>
                                            <input type="checkbox" checked={is_crit}
                                                onclick={
                                                    let s = skill;
                                                    let p = passives.clone();
                                                    let up = up_cb.clone();
                                                    Callback::from(move |_| {
                                                        up.emit((i, s, p.clone(), !is_crit));
                                                    })
                                                }
                                            />
                                        </td>
                                        <td class={if is_crit { "dmg-cell crit" } else { "dmg-cell" }}>
                                            { format!("{:.1}", res) }
                                        </td>
                                        <td>
                                            <button class="add-buff-mini-btn" onclick={
                                                let s = skill;
                                                let p = passives.clone();
                                                let up = up_cb.clone();
                                                Callback::from(move |_| {
                                                    let mut p = p.clone();
                                                    p.push(CustomPassive::default());
                                                    up.emit((i, s, p.clone(), is_crit));
                                                })
                                            }>{"[+] Effect"}</button>
                                        </td>
                                    </tr>
                                    // ... (Main skill <tr> ends here)
                                    
                                    // --- NEW PROPERTIES SUB-ROW ---
                                    // --- SEAMLESS PROPERTIES SUB-ROW ---
                                    <tr class="skill-props-row">
                                        <td colspan="10" style="padding: 0 8px 8px 16px; border-top: none;">
                                            <div style="display: flex; gap: 16px; align-items: center; font-size: var(--fs-xs); color: var(--text-muted);">
                                                <span style="color: var(--accent);">{"↳ Props:"}</span>
                                    
                                                <span style="display: flex; align-items: center; gap: 4px;">
                                                    <span>{"Force"}</span>
                                                    <select class="table-input" style="width: auto;" onchange={
                                                        let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                        Callback::from(move |e: Event| {
                                                            let mut s = s;
                                                            let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                            s.properties.force_result = match val.as_str() {
                                                                "Hit" => Some(ForceResult::Hit), "Crit" => Some(ForceResult::Crit), _ => None,
                                                            };
                                                            up.emit((i, s, p.clone(), is_crit));
                                                        })
                                                    }>
                                                        <option value="None" selected={skill.properties.force_result.is_none()}>{"-"}</option>
                                                        <option value="Hit" selected={skill.properties.force_result == Some(ForceResult::Hit)}>{"Hit"}</option>
                                                        <option value="Crit" selected={skill.properties.force_result == Some(ForceResult::Crit)}>{"Crit"}</option>
                                                    </select>
                                                </span>
                                    
                                                <span style="display: flex; align-items: center; gap: 4px;">
                                                    <span>{"+Crit%"}</span>
                                                    <input type="number" class="table-input" style="width: 45px;" 
                                                        value={skill.properties.add_crit.map(|v| v.to_string()).unwrap_or_default()}
                                                        oninput={
                                                            let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                let mut s = s;
                                                                s.properties.add_crit = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse::<f32>().ok();
                                                                up.emit((i, s, p.clone(), is_crit));
                                                            })
                                                        }
                                                    />
                                                </span>
                                    
                                                <span style="display: flex; align-items: center; gap: 4px;">
                                                    <span>{"MP Back"}</span>
                                                    <input type="number" class="table-input" style="width: 45px;" 
                                                        value={skill.properties.mana_back.map(|v| v.to_string()).unwrap_or_default()}
                                                        oninput={
                                                            let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                let mut s = s;
                                                                s.properties.mana_back = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse::<u32>().ok();
                                                                up.emit((i, s, p.clone(), is_crit));
                                                            })
                                                        }
                                                    />
                                                </span>
                                    
                                                <span style="display: flex; align-items: center; gap: 4px;">
                                                    <span>{"HP Back"}</span>
                                                    <select class="table-input" style="width: auto;" onchange={
                                                        let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                        Callback::from(move |e: Event| {
                                                            let mut s = s;
                                                            let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                            if val == "None" {
                                                                s.properties.hp_back = None;
                                                            } else if let Ok(func) = DamageSource::from_str(&val) {
                                                                // Keep the current coef if switching functions, otherwise default to 1.0
                                                                let coef = s.properties.hp_back.map(|h| h.coef).unwrap_or(1.0);
                                                                s.properties.hp_back = Some(HpBack { func, coef });
                                                            }
                                                            up.emit((i, s, p.clone(), is_crit));
                                                        })
                                                    }>
                                                        <option value="None" selected={skill.properties.hp_back.is_none()}>{"-"}</option>
                                                        <option value="AP1" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::AP1)}>{"AP"}</option>
                                                        <option value="SP1" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::SP1)}>{"SP"}</option>
                                                        <option value="AP2" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::AP2)}>{"AP w/Range"}</option>
                                                        <option value="SP2" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::SP2)}>{"SP w/Range"}</option>
                                                        <option value="APSP1" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::APSP1)}>{"AP + SP"}</option>
                                                        <option value="APSP2" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::APSP2)}>{"AP + SP w/Range"}</option>
                                                        <option value="cHPm" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::cHPm)}>{"Max HP"}</option>
                                                        <option value="intHP" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::intHP)}>{"Current HP"}</option>
                                                        <option value="intMP" selected={skill.properties.hp_back.map(|h| h.func) == Some(DamageSource::intMP)}>{"Current MP"}</option>
                                                    </select>
                                                
                                                    // Coefficient Input (Only visible if an HP Back function is selected)
                                                    { if let Some(hp_b) = skill.properties.hp_back {
                                                        html! {
                                                            <>
                                                                <span style="color: var(--text-muted);">{"x"}</span>
                                                                <input type="number" step="0.01" class="table-input" style="width: 45px;"
                                                                    value={hp_b.coef.to_string()}
                                                                    oninput={
                                                                        let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                                        Callback::from(move |e: InputEvent| {
                                                                            let mut s = s;
                                                                            if let Some(mut hb) = s.properties.hp_back {
                                                                                hb.coef = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse().unwrap_or(0.0);
                                                                                s.properties.hp_back = Some(hb);
                                                                                up.emit((i, s, p.clone(), is_crit));
                                                                            }
                                                                        })
                                                                    }
                                                                />
                                                            </>
                                                        }
                                                    } else { html! {} }}
                                                </span>
                                    
                                                <span style="display: flex; align-items: center; gap: 4px; border-left: 1px solid var(--border-color); padding-left: 16px;">
                                                    <span>{"Stacking"}</span>
                                                    <input type="checkbox" checked={skill.properties.stacking.is_some()}
                                                        onclick={
                                                            let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                            Callback::from(move |e: MouseEvent| {
                                                                let mut s = s;
                                                                let checked = e.target_unchecked_into::<web_sys::HtmlInputElement>().checked();
                                                                s.properties.stacking = if checked { Some(StackingFunction { stack_limit: 1, stacks: 0, formula: StackingFormula::Normal, target: 0 }) } else { None };
                                                                up.emit((i, s, p.clone(), is_crit));
                                                            })
                                                        }
                                                    />
                                                </span>
                                    
                                                { if let Some(st) = skill.properties.stacking {
                                                    html! {
                                                        <>
                                                            <span style="display: flex; align-items: center; gap: 4px;">
                                                                <span>{"Limit"}</span>
                                                                <input type="number" class="table-input" style="width: 40px;" value={st.stack_limit.to_string()}
                                                                    oninput={
                                                                        let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                                        Callback::from(move |e: InputEvent| {
                                                                            let mut s = s;
                                                                            if let Some(mut stack) = s.properties.stacking {
                                                                                stack.stack_limit = e.target_unchecked_into::<web_sys::HtmlInputElement>().value().parse().unwrap_or(1);
                                                                                s.properties.stacking = Some(stack);
                                                                                up.emit((i, s, p.clone(), is_crit));
                                                                            }
                                                                        })
                                                                    }
                                                                />
                                                            </span>
                                                            
                                                            <span style="display: flex; align-items: center; gap: 4px;">
                                                                <span>{"Formula"}</span>
                                                                <select class="table-input" style="width: auto;" onchange={
                                                                    let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                                    Callback::from(move |e: Event| {
                                                                        let mut s = s;
                                                                        if let Some(mut stack) = s.properties.stacking {
                                                                            let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                            stack.formula = if val == "Weird" { StackingFormula::Weird } else { StackingFormula::Normal };
                                                                            s.properties.stacking = Some(stack);
                                                                            up.emit((i, s, p.clone(), is_crit));
                                                                        }
                                                                    })
                                                                }>
                                                                    <option value="Normal" selected={st.formula == StackingFormula::Normal}>{"Normal"}</option>
                                                                    <option value="Weird" selected={st.formula == StackingFormula::Weird}>{"Weird"}</option>
                                                                </select>
                                                            </span>

                                                            <span style="display: flex; align-items: center; gap: 4px;">
                                                                <span>{"Target"}</span>
                                                                <select class="table-input" style="width: auto;" onchange={
                                                                    let s = skill; let p = passives.clone(); let up = up_cb.clone();
                                                                    Callback::from(move |e: Event| {
                                                                        let mut s = s;
                                                                        if let Some(mut stack) = s.properties.stacking {
                                                                            let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                            stack.target = val.parse().unwrap_or(0);
                                                                            s.properties.stacking = Some(stack);
                                                                            up.emit((i, s, p.clone(), is_crit));
                                                                        }
                                                                    })
                                                                }>
                                                                    <option value="0" selected={st.target == 0}>{"Skill 1"}</option>
                                                                    <option value="1" selected={st.target == 1}>{"Skill 2"}</option>
                                                                    <option value="2" selected={st.target == 2}>{"Skill 3"}</option>
                                                                    <option value="3" selected={st.target == 3}>{"Skill 4"}</option>
                                                                    <option value="4" selected={st.target == 4}>{"Skill 5"}</option>
                                                                </select>
                                                            </span>
                                                        </>
                                                    }
                                                } else { html! {} }}
                                    
                                            </div>
                                        </td>
                                    </tr>
                                    


                                    { for passives.iter().enumerate().map(|(p_idx, current_passive)| {
                                        let current_passive = current_passive.clone();
                                        let stat_options = match current_passive.target_type {
                                            TargetType::Primary   => &primary_options,
                                            TargetType::Secondary => &secondary_options,
                                            TargetType::Enemy     => &enemy_options,
                                        };
                                        let is_debuff = current_passive.target_type == TargetType::Enemy;

                                        html! {
                                            <tr key={format!("skill-{}-buff-{}", i, p_idx)} class="skill-buff-row">
                                                <td colspan="9">
                                                    <div class="buff-editor">
                                                        <span class="buff-prefix" style={if is_debuff { "color: #f85149;" } else { "" }}>
                                                            { if is_debuff { format!("↳ Debuff #{}", p_idx + 1) } else { format!("↳ Buff #{}", p_idx + 1) } }
                                                        </span>


                                                        <select onchange={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |e: Event| {
                                                                let mut p_list = p_list.clone();
                                                                if let Some(p) = p_list.get_mut(p_idx) {
                                                                    let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                    match val.as_str() {
                                                                        "Secondary" => {
                                                                            p.target_type = TargetType::Secondary;
                                                                            p.stat_name = "Haste".to_string();
                                                                        },
                                                                        "Enemy" => {
                                                                            p.target_type = TargetType::Enemy;
                                                                            p.stat_name = "All In".to_string();
                                                                        },
                                                                        _ => {
                                                                            p.target_type = TargetType::Primary;
                                                                            p.stat_name = "Strength".to_string();
                                                                        }
                                                                    }
                                                                    up.emit((i, s, p_list.clone(), is_crit));
                                                                }
                                                            })
                                                        }>
                                                            <option value="Primary" selected={current_passive.target_type == TargetType::Primary}>{"Primary"}</option>
                                                            <option value="Secondary" selected={current_passive.target_type == TargetType::Secondary}>{"Secondary"}</option>
                                                            <option value="Enemy" selected={current_passive.target_type == TargetType::Enemy}>{"Enemy Debuff"}</option>
                                                        </select>


                                                        <select onchange={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |e: Event| {
                                                                let mut p_list = p_list.clone();
                                                                if let Some(p) = p_list.get_mut(p_idx) {
                                                                    p.stat_name = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                    up.emit((i, s, p_list.clone(), is_crit));
                                                                }
                                                            })
                                                        }>
                                                            { for stat_options.iter().map(|opt| html! {
                                                                <option value={*opt} selected={&current_passive.stat_name == opt}>{opt}</option>
                                                            })}
                                                        </select>


                                                        <select onchange={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |e: Event| {
                                                                let mut p_list = p_list.clone();
                                                                if let Some(p) = p_list.get_mut(p_idx) {
                                                                    let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                    p.operation_type = match val.as_str() {
                                                                        "Multiplicative" => OperationType::Multiplicative,
                                                                        _ => OperationType::Additive,
                                                                    };
                                                                    up.emit((i, s, p_list.clone(), is_crit));
                                                                }
                                                            })
                                                        }>
                                                            <option value="Additive" selected={current_passive.operation_type == OperationType::Additive}>{"Add"}</option>
                                                            <option value="Multiplicative" selected={current_passive.operation_type == OperationType::Multiplicative}>{"Mult"}</option>
                                                        </select>

                                                        <input type="number" step="0.01" class="table-input buff-val-input" value={current_passive.value.to_string()} oninput={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                let raw = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                if let Ok(val) = raw.parse::<f32>() {
                                                                    let mut p_list = p_list.clone();
                                                                    if let Some(p) = p_list.get_mut(p_idx) {
                                                                        p.value = val;
                                                                        up.emit((i, s, p_list.clone(), is_crit));
                                                                    }
                                                                }
                                                            })
                                                        } />

                                                        <input type="number" step="1" class="table-input buff-val-input" value={current_passive.duration.unwrap_or(1000).to_string()} oninput={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                let raw = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
                                                                if let Ok(val) = raw.parse::<u32>() {
                                                                    let mut p_list = p_list.clone();
                                                                    if let Some(p) = p_list.get_mut(p_idx) {
                                                                        p.duration = Some(val);
                                                                        up.emit((i, s, p_list.clone(), is_crit));
                                                                    }
                                                                }
                                                            })
                                                        } />

                                                        <button class="mini-delete-btn" onclick={
                                                            let s = skill;
                                                            let p_list = passives.clone();
                                                            let up = up_cb.clone();
                                                            Callback::from(move |_| {
                                                                let mut p_list = p_list.clone();
                                                                p_list.remove(p_idx);
                                                                up.emit((i, s, p_list.clone(), is_crit));
                                                            })
                                                        }>{"DEL"}</button>
                                                    </div>
                                                </td>
                                            </tr>
                                        }
                                    })}
                                </>
                            }
                        })}
                    </tbody>
                </table>
            </div>
        }
}
