//! A local scientific calculator that can receive text from the on-screen keys.

use dioxus::prelude::*;

use crate::{
    math::{self, Statistics},
    state::AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Scientific,
    Statistics,
    Units,
    Algebra,
}

impl Mode {
    const ALL: [Self; 4] = [
        Self::Scientific,
        Self::Statistics,
        Self::Units,
        Self::Algebra,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Scientific => "Scientific",
            Self::Statistics => "Statistics",
            Self::Units => "Units",
            Self::Algebra => "Algebra",
        }
    }
}

#[component]
pub fn Calculator() -> Element {
    let state = use_context::<AppState>();
    let mut mode = use_signal(|| Mode::Scientific);
    let mut variable = use_signal(|| "x".to_owned());
    let mut result = use_signal(|| None::<Result<String, String>>);
    let mut calculator_input = state.keyboard.calculator_input;
    let mut clear_input = state.keyboard.calculator_input;
    let expression = state.keyboard.calculator_input.read().clone();

    rsx! {
        section { class: "calculator", aria_label: "Calculator",
            header { class: "panel-heading calculator-heading",
                div {
                    p { class: "eyebrow", "OFFLINE TOOL" }
                    h1 { class: "panel-title", "Calculator" }
                    p { class: "panel-subtitle", "Explore expressions, data, units, and real equations." }
                }
                span { class: "offline-badge",
                    span { class: "privacy-dot", aria_hidden: "true" }
                    "Runs locally"
                }
            }
            div { class: "calculator-card",
                nav { class: "calculator-modes", role: "tablist", aria_label: "Calculator mode",
                    for tab in Mode::ALL {
                        button {
                            key: "{tab.label()}",
                            class: "calculator-mode",
                            role: "tab",
                            aria_selected: mode() == tab,
                            onclick: move |_| {
                                mode.set(tab);
                                result.set(None);
                            },
                            "{tab.label()}"
                        }
                    }
                }
                p { class: "calculator-help",
                    match mode() {
                        Mode::Scientific => "Type or tap keys: 2pi, sqrt(9), sin(pi/2), sind(90), log(100), 5!.",
                        Mode::Statistics => "Enter comma-separated data, for example 2, 4, 4, 8.",
                        Mode::Units => "Enter a value and units, for example 12 km to mi.",
                        Mode::Algebra => "Simplify expressions, differentiate, or solve real linear/quadratic equations.",
                    }
                }
                label { class: "calculator-expression-field",
                    span { class: "calculator-field-label", "Expression" }
                    input {
                        id: "calculator-expression",
                        class: "calculator-input",
                        r#type: "text",
                        value: "{expression}",
                        aria_label: "Calculator expression",
                        placeholder: "Try 2pi + sqrt(16)",
                        oninput: move |event| calculator_input.set(event.value()),
                    }
                }
                if mode() == Mode::Algebra {
                    label { class: "calculator-variable",
                        span { class: "calculator-field-label", "Variable" }
                        input {
                            r#type: "text",
                            value: "{variable}",
                            aria_label: "Symbolic variable",
                            maxlength: 12,
                            oninput: move |event| variable.set(event.value()),
                        }
                    }
                }
                div { class: "calculator-actions",
                    if mode() != Mode::Algebra {
                        button {
                            class: "primary-action",
                            onclick: move |_| result.set(Some(calculate(
                                mode(),
                                "evaluate",
                                &state.keyboard.calculator_input.peek(),
                                &variable.peek(),
                            ))),
                            "Calculate"
                        }
                    }
                    if mode() == Mode::Algebra {
                        button {
                            class: "primary-action",
                            onclick: move |_| result.set(Some(calculate(
                                mode(),
                                "simplify",
                                &state.keyboard.calculator_input.peek(),
                                &variable.peek(),
                            ))),
                            "Simplify"
                        }
                        button {
                            class: "bar-button",
                            onclick: move |_| result.set(Some(calculate(
                                mode(),
                                "differentiate",
                                &state.keyboard.calculator_input.peek(),
                                &variable.peek(),
                            ))),
                            "Differentiate"
                        }
                        button {
                            class: "bar-button",
                            onclick: move |_| result.set(Some(calculate(
                                mode(),
                                "solve",
                                &state.keyboard.calculator_input.peek(),
                                &variable.peek(),
                            ))),
                            "Solve"
                        }
                    }
                    button {
                        class: "bar-button",
                        onclick: move |_| {
                            clear_input.set(String::new());
                            result.set(None);
                        },
                        "Clear"
                    }
                }
                if let Some(Ok(answer)) = result() {
                    p { class: "calculator-result", role: "status",
                        span { class: "result-label", "RESULT" }
                        "{answer}"
                    }
                }
                if let Some(Err(error)) = result() {
                    p { class: "calculator-result error", role: "alert", "{error}" }
                }
            }
            p { class: "calculator-hint",
                "The on-screen keyboard writes here while the calculator is open. No network or typed-text history is used."
            }
        }
    }
}

fn calculate(
    mode: Mode,
    operation: &str,
    expression: &str,
    variable: &str,
) -> Result<String, String> {
    match (mode, operation) {
        (Mode::Scientific, "evaluate") => math::evaluate(expression).map(math::format_number),
        (Mode::Statistics, "evaluate") => calculate_statistics(expression),
        (Mode::Units, "evaluate") => convert_expression(expression),
        (Mode::Algebra, "simplify") => math::simplify(expression),
        (Mode::Algebra, "differentiate") => math::differentiate(expression, variable),
        (Mode::Algebra, "solve") => math::solve_real(expression, variable).map(|roots| {
            if roots.is_empty() {
                "No real solutions.".into()
            } else {
                format!(
                    "{variable} = {}",
                    roots
                        .iter()
                        .copied()
                        .map(math::format_number)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }),
        _ => Err("Choose an operation for the active calculator mode.".into()),
    }
}

fn calculate_statistics(expression: &str) -> Result<String, String> {
    let values = expression
        .split(|character: char| character == ',' || character.is_whitespace())
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .parse::<f64>()
                .map_err(|_| format!("Not a number: {value}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let stats = math::statistics(&values)?;
    Ok(format_statistics(&stats))
}

fn format_statistics(stats: &Statistics) -> String {
    let sample_variance = stats
        .sample_variance
        .map(math::format_number)
        .unwrap_or_else(|| "n/a (need 2+ values)".into());
    [
        format!("Count: {}", stats.count),
        format!(
            "Min / max: {} / {}",
            math::format_number(stats.minimum),
            math::format_number(stats.maximum)
        ),
        format!(
            "Mean / median: {} / {}",
            math::format_number(stats.mean),
            math::format_number(stats.median)
        ),
        format!("Range: {}", math::format_number(stats.range)),
        format!(
            "Population variance: {}",
            math::format_number(stats.population_variance)
        ),
        format!(
            "Population standard deviation: {}",
            math::format_number(stats.population_standard_deviation)
        ),
        format!("Sample variance: {sample_variance}"),
        format!(
            "Sample standard deviation: {}",
            stats
                .sample_standard_deviation
                .map(math::format_number)
                .unwrap_or_else(|| "n/a".into())
        ),
        format!(
            "Mode: {}",
            if stats.modes.is_empty() {
                "none".into()
            } else {
                stats
                    .modes
                    .iter()
                    .copied()
                    .map(math::format_number)
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ),
        format!(
            "Q1 / Q3: {} / {}",
            math::format_number(stats.q1),
            math::format_number(stats.q3)
        ),
    ]
    .join(" · ")
}

fn convert_expression(expression: &str) -> Result<String, String> {
    let words: Vec<&str> = expression.split_whitespace().collect();
    let Some(to_position) = words
        .iter()
        .position(|word| word.eq_ignore_ascii_case("to"))
    else {
        return Err("Use the form: value from-unit to to-unit (for example 12 km to mi).".into());
    };
    if to_position < 2 || to_position + 1 >= words.len() {
        return Err("Use the form: value from-unit to to-unit (for example 12 km to mi).".into());
    }
    let value = words[0]
        .parse::<f64>()
        .map_err(|_| "Enter a numeric value before the unit.".to_owned())?;
    let from = words[1..to_position].join(" ");
    let to = words[to_position + 1..].join(" ");
    let converted = math::convert(value, &from, &to)?;
    Ok(format!(
        "{} {} = {} {}",
        words[0],
        from,
        math::format_number(converted),
        to
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{AppEnv, AppState};

    #[test]
    fn parses_statistics_and_unit_conversions_for_the_panel() {
        let stats = calculate_statistics("1, 2, 3, 4").unwrap();
        assert!(stats.contains("Mean / median: 2.5 / 2.5"), "{stats}");
        assert!(stats.contains("Q1 / Q3: 1.75 / 3.25"), "{stats}");
        assert_eq!(
            convert_expression("12 km to mi").unwrap(),
            "12 km = 7.456454306848 mi"
        );
        assert_eq!(
            convert_expression("1 square meter to square feet").unwrap(),
            "1 square meter = 10.76391041671 square feet"
        );
        assert!(calculate_statistics("1, nope").is_err());
        assert!(convert_expression("12 km").is_err());
    }

    #[test]
    fn panel_renders_each_calculator_mode_and_expression_entry() {
        fn root() -> Element {
            use_context_provider(|| AppState::load(&AppEnv::isolated()));
            rsx! { Calculator {} }
        }

        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for content in [
            "Scientific",
            "Statistics",
            "Units",
            "Algebra",
            r#"aria-label="Calculator expression""#,
            "Calculate",
            "on-screen keyboard writes here",
        ] {
            assert!(html.contains(content), "{content}: {html}");
        }
    }
}
