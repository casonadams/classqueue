use crate::model::{Assignment, Course};

/// A hypothetical single points-based gradebook, including all remaining work.
/// These totals and the target are supplied by the student, not inferred from a letter grade.
#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub target_percent: f64,
    pub earned_points: f64,
    pub completed_points: f64,
    pub remaining_points: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioError {
    InvalidTarget,
    InvalidEarnedPoints,
    InvalidCompletedPoints,
    InvalidRemainingPoints,
    NoRemainingPoints,
    TotalsTooLarge,
    InvalidRestPercent,
    InvalidRemainingShare,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    AlreadyMet,
    Attainable,
    Impossible,
}

#[derive(Debug, PartialEq)]
pub struct KnownItem {
    pub title: String,
    pub due: String,
    pub possible_points: Option<f64>,
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    /// Minimum average on all remaining work, before rounding for display.
    /// Values above 100 indicate that the target is impossible without extra credit.
    pub required_percent: f64,
    pub status: Status,
}

pub fn plan(input: Scenario) -> Result<Plan, ScenarioError> {
    if !input.target_percent.is_finite() || !(0.0..=100.0).contains(&input.target_percent) {
        return Err(ScenarioError::InvalidTarget);
    }
    if !input.earned_points.is_finite() || input.earned_points < 0.0 {
        return Err(ScenarioError::InvalidEarnedPoints);
    }
    if !input.completed_points.is_finite() || input.completed_points < 0.0 {
        return Err(ScenarioError::InvalidCompletedPoints);
    }
    if !input.remaining_points.is_finite() || input.remaining_points < 0.0 {
        return Err(ScenarioError::InvalidRemainingPoints);
    }
    if input.remaining_points == 0.0 {
        return Err(ScenarioError::NoRemainingPoints);
    }
    let total = input.completed_points + input.remaining_points;
    let required =
        (input.target_percent * total - 100.0 * input.earned_points) / input.remaining_points;
    if !total.is_finite() || !required.is_finite() {
        return Err(ScenarioError::TotalsTooLarge);
    }
    Ok(classify(required))
}

fn classify(required: f64) -> Plan {
    let status = if required <= 0.0 {
        Status::AlreadyMet
    } else if required > 100.0 {
        Status::Impossible
    } else {
        Status::Attainable
    };
    Plan {
        required_percent: required.max(0.0),
        status,
    }
}

pub fn weighted_plan(
    target_percent: f64,
    rest_percent: f64,
    remaining_share: f64,
) -> Result<Plan, ScenarioError> {
    if !target_percent.is_finite() || !(0.0..=100.0).contains(&target_percent) {
        return Err(ScenarioError::InvalidTarget);
    }
    if !rest_percent.is_finite() || !(0.0..=100.0).contains(&rest_percent) {
        return Err(ScenarioError::InvalidRestPercent);
    }
    if !remaining_share.is_finite() || remaining_share <= 0.0 || remaining_share > 100.0 {
        return Err(ScenarioError::InvalidRemainingShare);
    }
    let required =
        (100.0 * target_percent - rest_percent * (100.0 - remaining_share)) / remaining_share;
    if !required.is_finite() {
        return Err(ScenarioError::TotalsTooLarge);
    }
    Ok(classify(required))
}

pub fn known_items(course: &Course, assignments: &[Assignment]) -> Vec<KnownItem> {
    assignments
        .iter()
        .filter(|item| {
            item.scope() == course.scope() && test_or_quiz(&item.title) && unscored(&item.points)
        })
        .map(|item| KnownItem {
            title: item.title.clone(),
            due: item.due.clone(),
            possible_points: possible_points(&item.points),
        })
        .collect()
}

pub(crate) fn test_or_quiz(title: &str) -> bool {
    title.split(|c: char| !c.is_alphanumeric()).any(|word| {
        ["test", "tests", "quiz", "quizzes", "exam", "exams"]
            .iter()
            .any(|term| word.eq_ignore_ascii_case(term))
    })
}

fn unscored(points: &str) -> bool {
    let earned = points
        .split_once('/')
        .map_or(points, |(earned, _)| earned)
        .trim();
    earned.is_empty() || earned == "-" || earned == "--" || earned == "\u{2014}"
}

fn possible_points(points: &str) -> Option<f64> {
    let (_, possible) = points.split_once('/')?;
    let normalized = possible.trim().to_ascii_lowercase();
    let number = normalized
        .strip_suffix("points")
        .or_else(|| normalized.strip_suffix("pts."))
        .or_else(|| normalized.strip_suffix("pts"))
        .unwrap_or(&normalized);
    let value: f64 = number.trim().replace(',', "").parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}
