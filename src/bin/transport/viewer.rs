use std::path::PathBuf;

use eframe::egui;
use egui_plotter::EguiBackend;
use mathcomp::transport::{Grid, Profile, Solution, X_MAX, solve};
use plotters::prelude::*;

use super::{draw_plot, save_result};

struct View {
    grid: Grid,
    finals: Vec<(Profile, Solution)>,
    selected: usize,
    solution: Solution,
}

impl View {
    fn new(grid: Grid) -> Result<Self, String> {
        Self::at_time(grid, 0, grid.final_time())
    }

    fn at_time(grid: Grid, selected: usize, time: f64) -> Result<Self, String> {
        let boundary_grid = Grid::new(
            grid.step(),
            grid.courant(),
            X_MAX / grid.speed(),
            grid.speed(),
        )?;
        let finals = Profile::PROFILES
            .into_iter()
            .map(|profile| solve(&boundary_grid, profile).map(|end| (profile, end)))
            .collect::<Result<Vec<_>, _>>()?;
        let slice_grid = Grid::new(
            grid.step(),
            grid.courant(),
            time.min(finals[selected].1.time),
            grid.speed(),
        )?;
        let solution = solve(&slice_grid, finals[selected].0)?;

        Ok(Self {
            grid,
            finals,
            selected,
            solution,
        })
    }

    fn reconfigure(&mut self, h: f64, r: f64, a: f64) -> Result<(), String> {
        let grid = Grid::new(h, r, self.grid.final_time(), a)?;

        *self = Self::at_time(grid, self.selected, self.solution.time)?;

        Ok(())
    }

    fn profile(&self) -> Profile {
        self.finals[self.selected].0
    }

    fn limit(&self) -> f64 {
        self.finals[self.selected].1.time
    }

    fn compute(&self, selected: usize, time: f64) -> Result<Solution, String> {
        let (profile, end) = &self.finals[selected];

        if !time.is_finite() || !(0. ..=end.time).contains(&time) {
            return Err(format!("Expected finite 0 <= t <= {}", end.time));
        }

        let grid = Grid::new(
            self.grid.step(),
            self.grid.courant(),
            time,
            self.grid.speed(),
        )?;

        solve(&grid, *profile)
    }

    fn seek(&mut self, time: f64) -> Result<(), String> {
        self.solution = self.compute(self.selected, time)?;
        Ok(())
    }

    fn select_profile(&mut self, selected: usize) -> Result<(), String> {
        let time = self.solution.time.min(self.finals[selected].1.time);

        self.solution = self.compute(selected, time)?;
        self.selected = selected;

        Ok(())
    }
}

struct Parameters {
    h: f64,
    r: f64,
    a: f64,
}

struct App {
    view: View,
    parameters: Parameters,
    directory: PathBuf,
    status: String,
}

impl App {
    fn new(view: View, directory: PathBuf) -> Self {
        let parameters = Parameters {
            h: view.grid.step(),
            r: view.grid.courant(),
            a: view.grid.speed(),
        };

        Self {
            view,
            parameters,
            directory,
            status: String::new(),
        }
    }

    fn apply_parameters(&mut self) {
        self.status = self
            .view
            .reconfigure(self.parameters.h, self.parameters.r, self.parameters.a)
            .err()
            .unwrap_or_default();
    }

    fn parameter_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (label, value) in [
                ("h:", &mut self.parameters.h),
                ("r:", &mut self.parameters.r),
                ("a:", &mut self.parameters.a),
            ] {
                ui.label(label);
                ui.add(egui::DragValue::new(value).speed(0.01).max_decimals(12));
            }

            if ui.button("Apply parameters").clicked() {
                self.apply_parameters();
            }
        });

        ui.label("Requirements: h > 0, r > 0, a > 0 and 35/h >= 2.");
        ui.label(format!(
            "Active: h = {}, r = {}, a {}, τ = r*h/a = {}, N = {};",
            self.view.grid.step(),
            self.view.grid.courant(),
            self.view.grid.speed(),
            self.view.grid.time_step(),
            self.view.grid.intervals(),
        ));
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let mut selected = self.view.selected;

        ui.horizontal_wrapped(|ui| {
            ui.label("Initial profile:");
            egui::ComboBox::from_id_salt("profile")
                .selected_text(self.view.profile().name())
                .show_ui(ui, |ui| {
                    for (index, (profile, _)) in self.view.finals.iter().enumerate() {
                        ui.selectable_value(&mut selected, index, profile.name());
                    }
                });
        });

        if selected != self.view.selected {
            self.status = self.view.select_profile(selected).err().unwrap_or_default();
        }

        self.parameter_controls(ui);
        self.time_controls(ui);

        if self.view.grid.courant() > 1. {
            ui.colored_label(
                egui::Color32::YELLOW,
                "Warning: r > 1 violates Godunov & Lax CFL stability.",
            );
        }

        ui.label(&self.status);
    }

    fn time_controls(&mut self, ui: &mut egui::Ui) {
        let mut time = self.view.solution.time;
        let limit = self.view.limit();

        ui.horizontal_wrapped(|ui| {
            let slider = ui.add(
                egui::Slider::new(&mut time, 0. ..=limit)
                    .text("t")
                    .show_value(false)
                    .max_decimals(12),
            );

            let input = ui.add(
                egui::DragValue::new(&mut time)
                    .range(0. ..=limit)
                    .speed(self.view.grid.time_step() / 10.)
                    .max_decimals(15),
            );

            if (slider.changed() || input.changed()) && time != self.view.solution.time {
                self.status = self.view.seek(time).err().unwrap_or_default();
            }

            if ui.button("Initial t").clicked() {
                self.status = self.view.seek(0.).err().unwrap_or_default();
            }

            if ui.button("Final t").clicked() {
                self.status = self.view.seek(limit).err().unwrap_or_default();
            }

            if ui
                .button("Save slice (CSV + PNG)")
                .on_hover_text(format!(
                    "Save the displayed slice to {}.",
                    self.directory.display()
                ))
                .clicked()
            {
                self.save_slice();
            }
        });

        ui.label(format!(
            "0 <= t <= {limit:.5}; displayed t = {:.5}, steps = {}.",
            self.view.solution.time, self.view.solution.steps
        ));
    }

    fn show(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("controls").show(ctx, |ui| self.controls(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            let root = EguiBackend::new(ui).into_drawing_area();
            if let Err(err) = draw_plot(
                &root,
                &self.view.grid,
                self.view.profile(),
                &self.view.solution,
            ) {
                self.status = format!("Failed to draw: {err}");
            }
        });
    }

    fn save_slice(&mut self) {
        self.status = match save_result(
            &self.directory,
            &self.view.grid,
            self.view.profile(),
            &self.view.solution,
        ) {
            Ok(()) => format!(
                "Saved t = {} to {}(.csv, .png)",
                self.view.solution.time,
                self.directory
                    .join(self.view.profile().file_stem())
                    .display()
            ),
            Err(err) => err,
        };
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.show(ctx);
    }
}

fn window_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        #[cfg(windows)]
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400., 800.])
            .with_min_inner_size([1000., 600.]),
        ..Default::default()
    }
}

pub(super) fn run_window(grid: Grid, directory: PathBuf) -> Result<(), String> {
    let view = View::new(grid)?;

    eframe::run_native(
        "Transport equation",
        window_options(),
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new(view, directory)))
        }),
    )
    .map_err(|err| format!("Failed to open viewer: {err}. Use --no-gui for file output only."))
}

#[cfg(test)]
#[path = "../../../tests/unit/transport_viewer.rs"]
mod tests;
