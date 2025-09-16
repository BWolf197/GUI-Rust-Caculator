use eframe::{egui, App, Frame};

struct CalculatorApp {
    input: String,
    result: String,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            input: String::new(),
            result: String::from("0"),
        }
    }
}

impl App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rust GUI Calculator");

            ui.label("Input:");
            ui.text_edit_singleline(&mut self.input);
            ui.label(format!("Result: {}", self.result));
            ui.separator();

            let buttons = [
                ["7", "8", "9", "/"],
                ["4", "5", "6", "*"],
                ["1", "2", "3", "-"],
                ["0", ".", "C", "+"],
            ];

            for row in buttons.iter() {
                ui.horizontal(|ui| {
                    for &b in row {
                        if ui.button(b).clicked() {
                            match b {
                                "C" => self.input.clear(),
                                _ => self.input.push_str(b),
                            }
                        }
                    }
                });
            }

            if ui.button("Calculate").clicked() {
                match eval_expression(&self.input) {
                    Ok(val) => self.result = val.to_string(),
                    Err(e) => self.result = format!("Error: {}", e),
                }
            }
        });
    }
}

fn eval_expression(expr: &str) -> Result<f64, String> {
    meval::eval_str(expr).map_err(|e| e.to_string())
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Rust GUI Calculator",
        options,
        Box::new(|_cc| Box::new(CalculatorApp::default())),
    )
}
