use std::{fs, path::Path};

pub struct InputLine {
    pub n: usize,
    pub a: f64,
    pub c: f64,
    pub b: f64,
    pub f: f64,
    pub ε: Option<f64>,
    pub γ: Option<f64>,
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
            "line {line_no}: expected at least 5 values (N; a[i]; c[i]; b[i]; f[i]; ...), got {}",
            tokens.len()
        ));
    }

    Ok(InputLine {
        n: tokens[0] as usize,
        a: tokens[1],
        c: tokens[2],
        b: tokens[3],
        f: tokens[4],
        ε: if tokens.len() > 5 {
            Some(tokens[5])
        } else {
            None
        },
        γ: if tokens.len() > 6 {
            Some(tokens[6])
        } else {
            None
        },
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
