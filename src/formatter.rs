use antex::{Color, ColorMode, StyledText, Text};

const GUTTER: usize = 250;

pub fn text_green_ok(cm: ColorMode) -> Text {
    Text::new(cm).green().s("ok")
}

pub fn text_parsing_test_file(cm: ColorMode, file_path: &str) -> Text {
    Text::new(cm)
        .s("\n  Parsing test file: ")
        .blue()
        .s(file_path)
        .r(' ')
        .repeat('.', GUTTER - 21 - file_path.len())
        .s(' ')
}

pub fn text_executing_test_case(
    cm: ColorMode,
    test_id: &str,
    model_name: &str,
    invocable_name: &str,
) -> Text {
    Text::new(cm)
        .s("Executing test case: ")
        .bold()
        .white()
        .s("id: ")
        .reset()
        .blue()
        .s(test_id)
        .reset()
        .bold()
        .white()
        .s(", model name: ")
        .reset()
        .blue()
        .s(model_name)
        .reset()
        .bold()
        .white()
        .s(", invocable name: ")
        .reset()
        .blue()
        .s(invocable_name)
        .r(' ')
        .repeat(
            '.',
            GUTTER - 57 - test_id.len() - model_name.len() - invocable_name.len(),
        )
        .s(' ')
}

pub fn text_success_execution_time_remarks(cm: ColorMode, time: u128, remarks: &str) -> Text {
    Text::new(cm)
        .green()
        .s("success")
        .r(' ')
        .s(time)
        .s(" µs")
        .s(' ')
        .s(remarks)
}

pub fn text_failure_execution_time_remarks(cm: ColorMode, time: u128, remarks: &str) -> Text {
    Text::new(cm)
        .red()
        .s("failure")
        .r(' ')
        .s(time)
        .s(" µs")
        .s(' ')
        .yellow()
        .s(remarks)
        .reset()
}

pub fn text_summary_table(
    cm: ColorMode,
    total_count: usize,
    success_count: usize,
    failure_count: usize,
) -> Text {
    let (success_percentage, failure_percentage) = perc(total_count, success_count, failure_count);
    let color_success = if success_count > 0 {
        Color::Green
    } else {
        Color::White
    };
    let color_failure = if failure_count > 0 {
        Color::Red
    } else {
        Color::White
    };
    Text::new(cm)
        .s("┌─────────┬───────┬─────────┐\n")
        .s("│")
        .cyan()
        .bold()
        .s("  TOTAL  ")
        .r("│ ")
        .cyan()
        .bold()
        .s(format!("{:>5}", total_count))
        .r(" │")
        .repeat(' ', 9)
        .s("│\n")
        .s("├─────────┼───────┼─────────┤\n")
        .s("│ ")
        .color(color_success)
        .s("Success")
        .r(" │ ")
        .color(color_success)
        .s(format!("{:>5}", success_count))
        .r(" │")
        .color(color_success)
        .s(format!("{:>7.2}%", success_percentage))
        .r(" │\n")
        .s("│ ")
        .color(color_failure)
        .s("Failure")
        .r(" │ ")
        .color(color_failure)
        .s(format!("{:>5}", failure_count))
        .r(" │")
        .color(color_failure)
        .s(format!("{:>7.2}%", failure_percentage))
        .r(" │\n")
        .s("└─────────┴───────┴─────────┘")
}

/// Calculates percentages.
fn perc(total: usize, success: usize, failure: usize) -> (f64, f64) {
    if total > 0 {
        (
            (success * 100) as f64 / total as f64,
            (failure * 100) as f64 / total as f64,
        )
    } else {
        (0.0, 0.0)
    }
}
