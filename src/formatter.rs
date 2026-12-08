use antex::{Color, ColorMode, StyledText, Text};

pub fn text_green_ok(cm: ColorMode) -> Text {
    Text::new(cm).green().s("ok").reset()
}

pub fn text_parsing_test_file(cm: ColorMode, file_path: &str) -> Text {
    Text::new(cm)
        .s("\nParsing file: ")
        .blue()
        .s(file_path)
        .r(" ")
}

pub fn text_executing_test_case(
    cm: ColorMode,
    test_id: &str,
    model_name: &str,
    invocable_name: &str,
) -> Text {
    Text::new(cm)
        .s("Test: ")
        .bold()
        .white()
        .s("id: ")
        .reset()
        .blue()
        .s(test_id)
        .reset()
        .bold()
        .white()
        .s(", model: ")
        .reset()
        .blue()
        .s(model_name)
        .reset()
        .bold()
        .white()
        .s(", invocable: ")
        .reset()
        .blue()
        .s(invocable_name)
        .r(" ")
}

pub fn text_success_execution_time_remarks(cm: ColorMode, time: u128, remarks: &str) -> Text {
    Text::new(cm)
        .green()
        .s("success")
        .r(' ')
        .s(time)
        .s(" µs ")
        .s(remarks)
}

pub fn text_failure_execution_time_remarks(cm: ColorMode, time: u128, remarks: &str) -> Text {
    Text::new(cm)
        .red()
        .s("failure")
        .r(' ')
        .s(time)
        .s(" µs ")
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
    let (success_percentage, failure_percentage) =
        percentage(total_count, success_count, failure_count);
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
        .s(format!("{total_count:>5}"))
        .r(" │")
        .repeat(' ', 9)
        .s("│\n")
        .s("├─────────┼───────┼─────────┤\n")
        .s("│ ")
        .color(color_success)
        .s("Success")
        .r(" │ ")
        .color(color_success)
        .s(format!("{success_count:>5}"))
        .r(" │")
        .color(color_success)
        .s(format!("{success_percentage:>7.2}%"))
        .r(" │\n")
        .s("│ ")
        .color(color_failure)
        .s("Failure")
        .r(" │ ")
        .color(color_failure)
        .s(format!("{failure_count:>5}"))
        .r(" │")
        .color(color_failure)
        .s(format!("{failure_percentage:>7.2}%"))
        .r(" │\n")
        .s("└─────────┴───────┴─────────┘")
}

/// Calculates percentages.
#[allow(clippy::cast_precision_loss)]
fn percentage(total: usize, success: usize, failure: usize) -> (f64, f64) {
    if total > 0 {
        (
            (success as f64) * 100.0 / (total as f64),
            (failure as f64) * 100.0 / (total as f64),
        )
    } else {
        (0.0, 0.0)
    }
}
