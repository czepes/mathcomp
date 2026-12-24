use std::{fs, path::Path};

const DEFAULT_EPS: f64 = 1e-5;

pub struct InputLine {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub εs: Vec<f64>,
    pub range: Option<(f64, f64)>,
}

fn parse_line(line: &str, line_no: usize) -> Result<InputLine, String> {
    let trimmed = line.trim().trim_end_matches(';');

    if trimmed.is_empty() {
        return Err(format!("line {line_no}: empty line"));
    }

    let tokens: Vec<f64> = trimmed
        .split(';')
        .map(|token| token.trim())
        .filter(|token| !token.is_empty())
        .map(|token| {
            token
                .parse::<f64>()
                .map_err(|err| format!("line {line_no}: cannot parse '{token}' as <f64>: {err}"))
        })
        .collect::<Result<Vec<f64>, String>>()?;

    if tokens.len() < 5 {
        return Err(format!(
            "line {line_no}: expected at least 4 values (a; b; c; l; r; ...), got {}",
            tokens.len()
        ));
    }

    let (coeffs, rest) = tokens.split_at(3);
    let (range, εs) = rest.split_at(2);

    let range = if range[0].is_nan() {
        None
    } else {
        Some((range[0], range[1]))
    };

    let εs = if εs.is_empty() {
        Vec::from([DEFAULT_EPS])
    } else {
        εs.to_vec()
    };

    Ok(InputLine {
        a: coeffs[0],
        b: coeffs[1],
        c: coeffs[2],
        εs,
        range,
    })
}

pub fn read_input(path: &Path) -> Result<Vec<InputLine>, String> {
    let content = fs::read_to_string(path).map_err(|err| format!("{err}"))?;

    content
        .lines()
        .skip(1)
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("#")
        })
        .enumerate()
        .map(|(i, line)| parse_line(line, i + 1))
        .collect()
}
