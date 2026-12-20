use crate::model::{Assignment, Course, Lane, Progress, lane};

/// A forecast over the work currently posted in the imported gradebook.
#[derive(Debug, PartialEq)]
pub struct Forecast {
    /// Smallest number of assignments that must earn full credit, or None if impossible.
    pub minimum: Option<Vec<String>>,
    /// Required points-weighted average on posted unscored tests and quizzes.
    pub tests_needed: Option<f64>,
    pub assumptions: String,
}

struct CategoryState<'a> {
    name: &'a str,
    earned: f64,
    possible: f64,
    weight: f64,
    added_possible: f64,
}

struct Candidate<'a> {
    title: &'a str,
    category: usize,
    gain: f64,
    test: bool,
    unscored: bool,
}

fn number(text: &str) -> Option<f64> {
    let normalized = text.trim().to_ascii_lowercase();
    let value = normalized
        .strip_suffix("points")
        .or_else(|| normalized.strip_suffix("pts."))
        .or_else(|| normalized.strip_suffix("pts"))
        .unwrap_or(&normalized)
        .trim()
        .replace(',', "")
        .parse::<f64>()
        .ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

use crate::planner::test_or_quiz;

/// Forecasts only posted work. Returns an error rather than guessing an unsupported gradebook.
pub fn forecast(
    course: &Course,
    entries: &[Assignment],
    progress: &Progress,
    target: f64,
) -> Result<Forecast, String> {
    if !target.is_finite() || !(0.0..=100.0).contains(&target) {
        return Err("Target must be between 0 and 100 percent".into());
    }
    let percent_text = course.percent.trim().trim_end_matches('%').trim();
    let reported = number(percent_text).ok_or("A numeric reported grade is required")?;
    if reported > 100.0 {
        return Err("Reported grade must be between 0 and 100 percent".into());
    }
    if course.categories.is_empty() {
        return Err("Imported category totals are required".into());
    }
    let weighted = course
        .categories
        .iter()
        .any(|category| category.weight.is_some());
    let mut categories = Vec::with_capacity(course.categories.len());
    for category in &course.categories {
        if category.name.trim().is_empty()
            || categories
                .iter()
                .any(|c: &CategoryState<'_>| c.name == category.name)
            || !category.earned.is_finite()
            || !category.possible.is_finite()
            || category.earned < 0.0
            || category.possible <= 0.0
            || category.earned > category.possible
        {
            return Err("Invalid or duplicate category totals".into());
        }
        let weight = if weighted {
            let weight = category.weight.ok_or("Category weights are incomplete")?;
            if !weight.is_finite() || !(0.0..=100.0).contains(&weight) {
                return Err("Invalid category weight".into());
            }
            weight
        } else {
            0.0
        };
        categories.push(CategoryState {
            name: &category.name,
            earned: category.earned,
            possible: category.possible,
            weight,
            added_possible: 0.0,
        });
    }
    if weighted {
        let weights: f64 = categories.iter().map(|c| c.weight).sum();
        if (weights - 100.0).abs() > 0.01 {
            return Err("Category weights must add up to 100 percent".into());
        }
    } else {
        let total: f64 = categories.iter().map(|c| c.possible).sum();
        if !total.is_finite() {
            return Err("Category totals are too large".into());
        }
        for category in &mut categories {
            category.weight = 100.0 * category.possible / total;
        }
    }
    let current: f64 = categories
        .iter()
        .map(|c| c.weight * c.earned / c.possible)
        .sum();
    // A displayed integer or decimal percentage may have been rounded to its last digit.
    let decimals = percent_text
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len().min(10));
    let tolerance = 0.5 * 10_f64.powi(-(decimals as i32)) + 1e-8;
    if !current.is_finite() || (current - reported).abs() > tolerance {
        return Err("Imported category totals do not match the reported grade".into());
    }

    let mut candidates = Vec::new();
    let mut observed_earned = vec![0.0; categories.len()];
    let mut observed_possible = vec![0.0; categories.len()];
    for entry in entries
        .iter()
        .filter(|entry| entry.scope() == course.scope())
    {
        let (raw_earned, raw_possible) = entry
            .points
            .split_once('/')
            .ok_or_else(|| format!("Points are unknown for {}", entry.title))?;
        let possible = number(raw_possible)
            .filter(|value| *value > 0.0)
            .ok_or_else(|| format!("Points are unknown for {}", entry.title))?;
        let raw_earned = raw_earned.trim();
        let unscored = raw_earned.is_empty() || matches!(raw_earned, "-" | "--" | "\u{2014}");
        let earned = if unscored {
            0.0
        } else {
            number(raw_earned)
                .filter(|value| *value <= possible)
                .ok_or_else(|| format!("Invalid score for {}", entry.title))?
        };
        let index = categories
            .iter()
            .position(|c| entry.category.as_deref() == Some(c.name))
            .ok_or_else(|| format!("Category is unknown for {}", entry.title))?;
        if unscored {
            categories[index].added_possible += possible;
        } else {
            observed_earned[index] += earned;
            observed_possible[index] += possible;
        }
        if lane(entry, progress) != Lane::TurnedIn && (unscored || entry.missing) {
            candidates.push(Candidate {
                title: &entry.title,
                category: index,
                gain: possible - earned,
                test: test_or_quiz(&entry.title),
                unscored,
            });
        }
    }
    for (i, category) in categories.iter().enumerate() {
        if observed_earned[i] > category.earned + 1e-7
            || observed_possible[i] > category.possible + 1e-7
            || !category.added_possible.is_finite()
        {
            return Err("Assignment scores conflict with imported category totals".into());
        }
    }

    let total_possible: f64 = categories
        .iter()
        .map(|c| c.possible + c.added_possible)
        .sum();
    if !total_possible.is_finite() {
        return Err("Projected totals are too large".into());
    }
    // In a flat gradebook, category weights change as new points enter the denominator.
    let coefficient = |index: usize| {
        if weighted {
            categories[index].weight
                / (categories[index].possible + categories[index].added_possible)
        } else {
            100.0 / total_possible
        }
    };
    let baseline: f64 = categories
        .iter()
        .enumerate()
        .map(|(i, c)| coefficient(i) * c.earned)
        .sum();
    let mut gains: Vec<(&str, f64)> = candidates
        .iter()
        .map(|c| (c.title, coefficient(c.category) * c.gain))
        .collect();
    gains.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut grade = baseline;
    let mut chosen = Vec::new();
    for (title, gain) in gains {
        if grade + 1e-9 >= target {
            break;
        }
        if gain > 0.0 {
            grade += gain;
            chosen.push(title.to_owned());
        }
    }
    let minimum = (grade + 1e-9 >= target).then_some(chosen);
    let tests: Vec<&Candidate<'_>> = candidates.iter().filter(|c| c.test && c.unscored).collect();
    let tests_needed = if tests.is_empty() {
        None
    } else {
        let gain: f64 = tests.iter().map(|c| coefficient(c.category) * c.gain).sum();
        Some(if baseline >= target {
            0.0
        } else if gain == 0.0 {
            f64::INFINITY
        } else {
            100.0 * (target - baseline) / gain
        })
    };
    Ok(Forecast {
        minimum,
        tests_needed,
        assumptions: format!(
            "{} estimate for posted work only. Assumes missing work can earn full credit and all unscored work counts. Other unscored work, even if turned in, gets zero here. Check late credit with your teacher.",
            if weighted { "Weighted" } else { "Points-based" }
        ),
    })
}
