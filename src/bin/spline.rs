// Задание «Полиномиальные сплайны»: интерполяционный кубический сплайн S(x)
// с условиями S''(a) = S''(b) = 0 по таблице узлов функции f(x) на [a, b].
// Строятся два варианта таблицы: равномерная сетка и произвольная неравномерная.
//
// Запуск:
//   cargo run --release --bin spline -- <функция> <a> <b> <N> [seed] [--no-gui] [--no-png]
// Пример:
//   cargo run --release --bin spline -- sin -pi pi 8
//
// Что делает:
//   * печатает таблицы узлов в консоль;
//   * сохраняет два графика PNG (spline_<функция>_uniform.png / _random.png);
//   * открывает окно egui (egui-plotter), где те же графики рисуются на лету;
//     функцию, a, b, N и seed можно менять прямо в окне.

use std::{env, error::Error, f64::consts::PI, ops::Range, process};

use eframe::egui;
use egui_plotter::EguiBackend;
use mathcomp::spline::{CubicSpline, random_grid, uniform_grid};
use plotters::{coord::Shift, prelude::*};

// ---------------------------------------------------------------------------
// Тестовые функции
// ---------------------------------------------------------------------------

struct Func {
    key: &'static str,
    label: &'static str,
    f: fn(f64) -> f64,
}

fn f_sin(x: f64) -> f64 {
    x.sin()
}
fn f_xsin(x: f64) -> f64 {
    x * x.sin()
}
fn f_x2cos(x: f64) -> f64 {
    x * x * x.cos()
}
fn f_xexp(x: f64) -> f64 {
    x * (-x * x).exp()
}
fn f_abs(x: f64) -> f64 {
    x.abs()
}

const FUNCS: [Func; 5] = [
    Func {
        key: "sin",
        label: "sin(x)",
        f: f_sin,
    },
    Func {
        key: "xsin",
        label: "x sin(x)",
        f: f_xsin,
    },
    Func {
        key: "x2cos",
        label: "x² cos(x)",
        f: f_x2cos,
    },
    Func {
        key: "xexp",
        label: "x e^(-x²)",
        f: f_xexp,
    },
    Func {
        key: "abs",
        label: "|x|",
        f: f_abs,
    },
];

const SAMPLES: usize = 1000; // точек для отрисовки линий f(x) и S(x)

// ---------------------------------------------------------------------------
// Параметры и данные одного графика
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Params {
    func: usize,
    a: f64,
    b: f64,
    n: usize,
    seed: u64,
}

/// Всё, что нужно для отрисовки одного графика. Считается один раз
/// (а не на каждом кадре окна) и используется и для PNG, и для egui.
struct PlotData {
    name: String,
    title: String,
    xs: Vec<f64>,
    ys: Vec<f64>,
    f_line: Vec<(f64, f64)>,
    s_line: Vec<(f64, f64)>,
    y_range: Range<f64>,
    max_err: f64,
}

impl PlotData {
    fn new(name: &str, func: &Func, n: usize, xs: Vec<f64>) -> Result<Self, String> {
        let ys: Vec<f64> = xs.iter().map(|&x| (func.f)(x)).collect();
        let spline = CubicSpline::natural(&xs, &ys)?;

        let (a, b) = (xs[0], xs[xs.len() - 1]);
        let grid: Vec<f64> = (0..=SAMPLES)
            .map(|i| a + (b - a) * i as f64 / SAMPLES as f64)
            .collect();
        let f_line: Vec<(f64, f64)> = grid.iter().map(|&x| (x, (func.f)(x))).collect();
        let s_line: Vec<(f64, f64)> = grid.iter().map(|&x| (x, spline.eval(x))).collect();

        let max_err = f_line
            .iter()
            .zip(&s_line)
            .map(|(f, s)| (f.1 - s.1).abs())
            .fold(0., f64::max);

        // Диапазон по y: учитываем f, сплайн (он «выскакивает» между узлами) и узлы
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for &y in f_line.iter().chain(&s_line).map(|(_, y)| y).chain(&ys) {
            lo = lo.min(y);
            hi = hi.max(y);
        }
        let pad = ((hi - lo) * 0.08).max(0.1);

        Ok(Self {
            name: name.to_string(),
            title: format!("f(x) = {}: {name}, N = {n}", func.label),
            xs,
            ys,
            f_line,
            s_line,
            y_range: (lo - pad)..(hi + pad),
            max_err,
        })
    }
}

/// Равномерная и неравномерная сетки для заданных параметров.
fn build_plots(p: &Params) -> Result<[PlotData; 2], String> {
    if p.a >= p.b {
        return Err(String::from("expected a < b"));
    }
    if p.n == 0 {
        return Err(String::from("expected N > 0"));
    }
    let func = &FUNCS[p.func];
    Ok([
        PlotData::new("unigorm grid", func, p.n, uniform_grid(p.a, p.b, p.n))?,
        PlotData::new(
            &format!("random grid (seed = {})", p.seed),
            func,
            p.n,
            random_grid(p.a, p.b, p.n, p.seed),
        )?,
    ])
}

// ---------------------------------------------------------------------------
// Отрисовка: одна и та же функция для PNG (BitMapBackend) и окна (EguiBackend)
// ---------------------------------------------------------------------------

fn draw_plot<DB>(root: &DrawingArea<DB, Shift>, data: &PlotData) -> Result<(), Box<dyn Error>>
where
    DB: DrawingBackend,
    DB::ErrorType: 'static,
{
    root.fill(&WHITE)?;

    let (a, b) = (data.xs[0], data.xs[data.xs.len() - 1]);
    let mut chart = ChartBuilder::on(root)
        .caption(&data.title, ("sans-serif", 22))
        .margin(15)
        .x_label_area_size(40)
        .y_label_area_size(55)
        .build_cartesian_2d(a..b, data.y_range.clone())?;

    let fmt = |v: &f64| format!("{:.1}", if v.abs() < 1e-9 { 0. } else { *v });
    chart
        .configure_mesh()
        .x_desc("x")
        .y_desc("y")
        .x_label_formatter(&fmt)
        .y_label_formatter(&fmt)
        .light_line_style(WHITE.mix(0.0))
        .draw()?;

    // f(x) толще, S(x) тоньше и поверх: видно обе линии, даже когда они почти совпадают
    chart
        .draw_series(LineSeries::new(
            data.f_line.iter().copied(),
            BLUE.stroke_width(5),
        ))?
        .label("f(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE.stroke_width(3)));

    chart
        .draw_series(LineSeries::new(
            data.s_line.iter().copied(),
            RED.stroke_width(2),
        ))?
        .label("S(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED.stroke_width(2)));

    chart
        .draw_series(
            data.xs
                .iter()
                .zip(&data.ys)
                .map(|(&x, &y)| Circle::new((x, y), 5, BLACK.filled())),
        )?
        .label("yi = f(xi)")
        .legend(|(x, y)| Circle::new((x + 10, y), 5, BLACK.filled()));

    chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.85))
        .border_style(BLACK)
        .position(SeriesLabelPosition::UpperRight)
        .draw()?;

    root.present()?;
    Ok(())
}

fn save_png(path: &str, data: &PlotData) -> Result<(), Box<dyn Error>> {
    let root = BitMapBackend::new(path, (1000, 650)).into_drawing_area();
    draw_plot(&root, data)
}

fn png_path(func: &Func, index: usize) -> String {
    let suffix = if index == 0 { "uniform" } else { "random" };
    format!("./plots/spline_{}_{suffix}.png", func.key)
}

// ---------------------------------------------------------------------------
// Консольный вывод
// ---------------------------------------------------------------------------

fn print_table(data: &PlotData) {
    let clean = |v: f64| if v.abs() < 5e-9 { 0. } else { v }; // без «-0.00000000»
    println!("\nTable of nodes: {}", data.name);
    println!(
        "{:>3} | {:>14} | {:>14} | {:>10}",
        "i", "x_i", "yᵢ = f(xᵢ)", "hᵢ"
    );
    for i in 0..data.xs.len() {
        let h = if i + 1 < data.xs.len() {
            format!("{:.6}", data.xs[i + 1] - data.xs[i])
        } else {
            String::from("-")
        };
        println!(
            "{i:>3} | {:>14.8} | {:>14.8} | {h:>10}",
            clean(data.xs[i]),
            clean(data.ys[i])
        );
    }
    println!("max |f(x) - S(x)| on [a, b] ≈ {:.3e}", data.max_err);
}

// ---------------------------------------------------------------------------
// Окно egui
// ---------------------------------------------------------------------------

struct App {
    params: Params,
    plots: Result<[PlotData; 2], String>,
    status: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, params: Params) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let plots = build_plots(&params);
        Self {
            params,
            plots,
            status: String::new(),
        }
    }

    fn save_pngs(&mut self) {
        let Ok(plots) = &self.plots else {
            self.status = String::from("nothing to save: fix parameters");
            return;
        };
        let func = &FUNCS[self.params.func];
        let mut saved = Vec::new();
        for (i, data) in plots.iter().enumerate() {
            let path = png_path(func, i);
            match save_png(&path, data) {
                Ok(()) => saved.push(path),
                Err(e) => {
                    self.status = format!("failed to save {path}: {e}");
                    return;
                }
            }
        }
        self.status = format!("saved: {}", saved.join(", "));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut changed = false;
        let mut save = false;

        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("f(x):");
                egui::ComboBox::from_id_salt("func")
                    .selected_text(FUNCS[self.params.func].label)
                    .show_ui(ui, |ui| {
                        for (i, f) in FUNCS.iter().enumerate() {
                            changed |= ui
                                .selectable_value(&mut self.params.func, i, f.label)
                                .changed();
                        }
                    });

                ui.label("a:");
                changed |= ui
                    .add(egui::DragValue::new(&mut self.params.a).speed(0.05))
                    .changed();
                ui.label("b:");
                changed |= ui
                    .add(egui::DragValue::new(&mut self.params.b).speed(0.05))
                    .changed();

                ui.label("N:");
                changed |= ui
                    .add(egui::Slider::new(&mut self.params.n, 1..=100))
                    .changed();

                ui.label("seed:");
                changed |= ui
                    .add(egui::DragValue::new(&mut self.params.seed))
                    .changed();

                save = ui.button("Save as PNG").clicked();
            });

            match &self.plots {
                Ok(plots) => {
                    ui.label(format!(
                        "max |f - S|: uniform {:.3e}, random {:.3e}   {}",
                        plots[0].max_err, plots[1].max_err, self.status
                    ));
                }
                Err(msg) => {
                    ui.colored_label(egui::Color32::RED, msg);
                }
            }
        });

        if changed {
            self.plots = build_plots(&self.params);
            self.status.clear();
        }
        if save {
            self.save_pngs();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Ok(plots) = &self.plots {
                ui.columns(2, |columns| {
                    for (ui, data) in columns.iter_mut().zip(plots) {
                        let root = EguiBackend::new(ui).into_drawing_area();
                        if let Err(e) = draw_plot(&root, data) {
                            eprintln!("failed to draw: {e}");
                        }
                    }
                });
            }
        });
    }
}

fn run_window(params: Params) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1400., 720.]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Cubic spline",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc, params)))),
    );
    if let Err(e) = result {
        eprintln!("failed to open window: {e}");
    }
}

// ---------------------------------------------------------------------------
// Разбор аргументов и main
// ---------------------------------------------------------------------------

/// Число или кратное π: "2.5", "-3", "pi", "-pi", "2pi", "0.5*pi".
fn parse_num(text: &str) -> Result<f64, String> {
    let s = text.trim().to_lowercase();
    if let Some(coef) = s.strip_suffix("pi") {
        let coef = coef.trim_end_matches('*');
        let k = match coef {
            "" | "+" => 1.,
            "-" => -1.,
            c => c
                .parse::<f64>()
                .map_err(|_| format!("not a number: {text}"))?,
        };
        return Ok(k * PI);
    }
    s.parse::<f64>()
        .map_err(|_| format!("not a number: {text}"))
}

fn usage(program: &str) {
    println!("Interpolated cubic spline, S''(a) = S''(b) = 0");
    println!("Usage: {program} <function> <a> <b> <N> [seed] [--no-gui] [--no-png]");
    println!("  function : {}", FUNCS.map(|f| f.key).join(", "));
    println!("  a, b    : number or coefficient of pi (e.g. -pi, 2pi)");
    println!("  N       : number of steps on the grid (step h = (b - a)/N)");
    println!("  seed    : optional, impacts random grid generation");
    println!("  --no-gui: launch without graphical interface");
    println!("  --no-png: do not save plots as PNG images");
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let no_gui = args.iter().any(|a| a == "--no-gui");
    let no_png = args.iter().any(|a| a == "--no-png");
    let pos: Vec<&String> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with("--"))
        .collect();

    if pos.len() < 4 {
        usage(&args[0]);
        return;
    }

    let func = FUNCS
        .iter()
        .position(|f| f.key == pos[0])
        .unwrap_or_else(|| fail(&format!("unknown function '{}'", pos[0])));
    let params = Params {
        func,
        a: parse_num(pos[1]).unwrap_or_else(|e| fail(&e)),
        b: parse_num(pos[2]).unwrap_or_else(|e| fail(&e)),
        n: pos[3].parse().unwrap_or_else(|_| fail("expected N > 0")),
        seed: pos
            .get(4)
            .map(|s| s.parse().unwrap_or_else(|_| fail("seed must be integer")))
            .unwrap_or(1),
    };

    let plots = build_plots(&params).unwrap_or_else(|e| fail(&e));

    println!(
        "f(x) = {}, [a, b] = [{:.6}, {:.6}], N = {}",
        FUNCS[params.func].label, params.a, params.b, params.n
    );
    for data in &plots {
        print_table(data);
    }

    if !no_png {
        for (i, data) in plots.iter().enumerate() {
            let path = png_path(&FUNCS[params.func], i);
            match save_png(&path, data) {
                Ok(()) => println!("plot saved: {path}"),
                Err(e) => fail(&format!("failed to save {path}: {e}")),
            }
        }
    }

    if !no_gui {
        run_window(params);
    }
}
