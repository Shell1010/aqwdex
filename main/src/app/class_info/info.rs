use yew::prelude::*;

#[function_component(GlossaryPanel)]
pub fn glossary_panel() -> Html {
    // State to track the currently active tab
    let active_tab = use_state(|| "functions".to_string());

    let set_tab = |tab: &str| {
        let active_tab = active_tab.clone();
        let tab_str = tab.to_string();
        Callback::from(move |_| active_tab.set(tab_str.clone()))
    };

    html! {
        <div class="glossary-panel">
            // The peek-out handle
            <div class="glossary-handle">
                {"[ GLOSSARY ]"}
            </div>

            // The main content area
            <div class="glossary-content">
                
                // --- Top Navigation Row ---
                <div class="glossary-nav">
                    <button class={classes!("io-btn", if *active_tab == "functions" { "active" } else { "" })} 
                            onclick={set_tab("functions")}>{"Functions"}</button>
                    <button class={classes!("io-btn", if *active_tab == "properties" { "active" } else { "" })} 
                            onclick={set_tab("properties")}>{"Properties"}</button>
                    <button class={classes!("io-btn", if *active_tab == "stats" { "active" } else { "" })} 
                            onclick={set_tab("stats")}>{"Stats"}</button>
                </div>

                // --- Scrollable Body ---
                <div class="glossary-body">
                    { match active_tab.as_str() {
                        "functions" => html! { <FunctionsTab /> },
                        "properties" => html! { <MechanicsTab /> },
                        "stats" => html! { <StatsTab /> },
                        _ => html! {},
                    }}
                </div>
            </div>
        </div>
    }
}

// =====================================================================
// SUB-COMPONENTS FOR EACH TAB
// =====================================================================

#[function_component(FunctionsTab)]
fn functions_tab() -> Html {
    html! {
        <>
            <h3>{"Damage Functions & Math"}</h3>
            <p>{"Functions dictate the base mathematical scaling for your attacks and heals before enemy modifiers are applied."}</p>

            <h4>{"Attack Power (AP) Scaling"}</h4>
            <div class="formula-block">
                {"AP  = Weapon DPS + (0.1 × AP)"} <br/>
                {"AP w/Range  = 2(Weapon DPS + (0.1 × AP)) × Range"}
            </div>
            <p>{"Primarily used by physical classes. AP2 takes weapon range into account."}</p>

            <h4>{"Spell Power (SP) Scaling"}</h4>
            <div class="formula-block">
                {"SP  = Weapon DPS + (0.1 × SP)"} <br/>
                {"SP w/Range  = 2(Weapon DPS + (0.1 × SP)) × Range"}
            </div>
            <p>{"Utilized by magical classes. Scales identically to AP functions but uses Intelligence."}</p>

            <h4>{"Hybrid Scaling (APSP)"}</h4>
            <div class="formula-block">
                {"AP + SP = Weapon DPS + (0.1 × AP) + (0.1 × SP)"} <br/>
                {"AP + SP w/Range = 2 (Weapon DPS + (0.1 × AP) + (0.1 × SP)) × Range"}
            </div>
            <p>{"Combines both offensive stats. Usually the strongest functions in the game."}</p>

            <h4>{"Health/Resource Scaling"}</h4>
            <div class="formula-block">
                {"cHPm  = Max HP"} <br/>
                {"intHP = Current HP"} <br/>
                {"intMP = Current MP"}
            </div>
            <p>{"These formulas bypass standard weapon damage and scale entirely off the player's resource pools."}</p>
            
            <h4>{"Expected Value Calculation (not a game function)"}</h4>
            <div class="formula-block">
                {"EV = BaseDmg × [1.0 + (CritChance × CritMod)]"}
            </div>
            <p>{"The simulator runs purely on Expected Value to smooth out RNG variance over time. This is to simulate DPS without being inaccurate."}</p>
        </>
    }
}


#[function_component(MechanicsTab)]
fn mechanics_tab() -> Html {
    html! {
        <>
            <h3>{"Properties"}</h3>
            <p>{"A breakdown of how specific skill properties resolve in the simulator. For convenience and customisability, I didn't follow in-game logic 1:1. For example, Stacking Auras are meant to be attributed to functions internally, but due to the restrictive style of coding, I decided to put it under a skill property instead. This way calculations will be the same but I won't have to deal with AQW Spaghetti."}</p>

            <h4>{"Stacking Auras"}</h4>
            <p>{"When a skill maps to a stacking parameter, it looks backward at the timeline. The stack multiplier is determined by the total successful cast counts of its "}<span style="color:var(--accent);">{"Target Skill Index"}</span>{", clamped by the defined limit."}<span style="color:var(--accent);">{" Weird Stacking"}</span>{" is when a skill scales based on an aura, but the modifier doesn't begin at 1. This applies to some classes like Archfiend's 5th skill. As a result, you will deal less damage with 1 stack than with 0 stacks."}<span style="color:var(--accent);">{" Normal Stacking"}</span>{" is when the base stacking modifier is 1, as a result, the first stack will correctly deal more damage than with non-normal stacking. This is the case for majority of classes with stacking skills."}</p>
            <div class="formula-block">
                {"Weird  = BaseDmg × (stacks / 2)"} <br/>
                {"Normal = BaseDmg × ((stacks / 2) + 1)"}
            </div>
            
            <h4>{"Forced Results"}</h4>
            <p>{"Skills can bypass the Expected Value calculations by forcing a result:"}</p>
            <ul style="padding-left: 15px;">
                <li><strong style="color:var(--green);">{"Crit:"}</strong>{" Crit chance becomes 100% for this skill. As a result, it also doesn't miss."}</li>
                <li><strong style="color:var(--red);">{"Hit:"}</strong>{" Can never miss"}</li>
            </ul>

            <h4>{"HP / MP Back"}</h4>
            <p>{"The HP Back property is meant to simulate lifesteal (gain HP back after hitting an enemy). Again, because we're not following AQW's spaghetti coding style, we attribute lifesteal to the property of a skill, not its function. As a result, it's much more modifiable. MP Back is much more niche, and only applies to some specific classes in-game, it just gives you back mana based on the value."}</p>

            <h4>{"+Crit %"}</h4>
            <p>{"When this skill is used, it has additional crit modifier. Only some very specific classes have this effect, for example Not a Mod."}</p>
        </>
    }
}

#[function_component(StatsTab)]
fn stats_tab() -> Html {
    html! {
        <>
            <h3>{"Stat Conversions"}</h3>
            <p>
                {"Your Base Stats dictate your Secondary Stats depending on the class model. This will become a wall of text if I decided to explain it all, so have a "}
                <a 
                    href="https://docs.google.com/document/u/0/d/1oYy-6ExX13nLnjoNbd3BfsblT4_AZBFrDZT87AJPuno/mobilebasic" 
                    target="_blank" 
                    rel="noopener noreferrer"
                    style="color: var(--accent); text-decoration: underline; cursor: pointer;"
                >
                    {"look at this link."}
                </a>
            </p>
            <h4>{"Primary Stats"}</h4>
            <ul style="padding-left: 15px;">
                <li><strong>{"STR:"}</strong>{" Strength. Increases Attack Power which boosts physical damage. It also improves critical strike chance for melee classes."}</li>
                <li><strong>{"INT:"}</strong>{" Intelligence. Increases Spell Power which boosts magical damage. It also improves critical strike chance for caster classes."}</li>
                <li><strong>{"END:"}</strong>{" Endurance. The sole provider of HP, for every point in END, you get 5 HP."}</li>
                <li><strong>{"DEX:"}</strong>{" Dexterity. Valuable to melee-based classes, it increases haste, hit chance, and evasion chance. Dexterity only increases evasion chance for caster classes, however. "}</li>
                <li><strong>{"WIS:"}</strong>{" Wisdom. Valuable to caster classes, it increases hit chance, crit chance, and evasion chance. Wisdom only increases evasion chance for melee classes."}</li>
                <li><strong>{"LUK:"}</strong>{" Luck. Basically most overpowered enhancement in the game, buffs everything universally, Luck Hybrid benefits UNFAIRLY compared to other class models on this stat."}</li>
            </ul>

            <h4>{"Secondary Caps"}</h4>
            <p>{"Certain secondary stats have hard limits enforced by the game:"}</p>
            <div class="formula-block">
                {"All In Cap: 80.0%"} <br/>
                {"All Out (min) Cap: -90.0%"} <br/>
                {"Phy In: 80.0%"} <br/>
                {"Phy Out: N/A"} <br/>
                {"Mag In: 80.0%"} <br/>
                {"Mag Out: N/A"} <br/>
                {"Heal In: N/A"} <br/>
                {"Heal Out: N/A"} <br/>
                {"DoT In: 80.0%"} <br/>
                {"DoT Out: N/A"} <br/>
                {"Haste: 50.0%"}
            </div>

            <h4>{"Damage Types"}</h4>
            <p>{"The different damage types utilise different modifiers and logic."}</p>
            <div class="formula-block">
                {"Physical = All Out × Phy Out × All In × Phy In"} <br/>
                {"Magical = All Out × Mag Out × All In × Mag In"} <br/>
                {"Hybrid = All Out × Phy Out × All In × Phy In"} <br/>
                {"Damage Over Time = All Out (Static) × All Out (Dynamic) × DoT Out × All In × DoT In"}
            </div>
            <p>{"DoTs in AQW utilise a concept known as "}<span style="color:var(--accent);">{"squaring."}</span>{" This is where the game uses your All Out at the time of applying the DoT, and then uses your All Out again when the DoT ticks. They also do not Crit, nor do they use Weapon Boosts in their calculations."}</p>
        </>
    }
}