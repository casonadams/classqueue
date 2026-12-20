use classqueue::model::{Assignment, Course};
use classqueue::planner::{Scenario, ScenarioError, Status, plan, weighted_plan};

fn course() -> Course {
    serde_json::from_str(r#"{"courseId":"math-1","name":"Math","grade":"B","percent":"82%"}"#)
        .unwrap()
}

fn scenario() -> Scenario {
    Scenario {
        target_percent: 80.0,
        earned_points: 160.0,
        completed_points: 200.0,
        remaining_points: 100.0,
    }
}

#[test]
fn points_scenario_calculates_and_classifies_the_needed_average() {
    let p = plan(scenario()).unwrap();
    assert!((p.required_percent - 80.0).abs() < 1e-9);
    assert_eq!(p.status, Status::Attainable);
    let p = plan(Scenario {
        earned_points: 250.0,
        ..scenario()
    })
    .unwrap();
    assert_eq!(p.status, Status::AlreadyMet);
    assert_eq!(p.required_percent, 0.0);
    let p = plan(Scenario {
        target_percent: 100.0,
        earned_points: 100.0,
        ..scenario()
    })
    .unwrap();
    assert_eq!(p.status, Status::Impossible);
    assert!((p.required_percent - 200.0).abs() < 1e-9);
}

#[test]
fn requires_known_valid_inputs_and_nonzero_remaining_work() {
    assert_eq!(
        plan(Scenario {
            remaining_points: 0.0,
            ..scenario()
        })
        .unwrap_err(),
        ScenarioError::NoRemainingPoints
    );
    assert_eq!(
        plan(Scenario {
            target_percent: f64::NAN,
            ..scenario()
        })
        .unwrap_err(),
        ScenarioError::InvalidTarget
    );
    assert_eq!(
        plan(Scenario {
            completed_points: -1.0,
            ..scenario()
        })
        .unwrap_err(),
        ScenarioError::InvalidCompletedPoints
    );
    assert_eq!(
        weighted_plan(80.0, 90.0, 0.0).unwrap_err(),
        ScenarioError::InvalidRemainingShare
    );
    assert_eq!(
        weighted_plan(80.0, 101.0, 20.0).unwrap_err(),
        ScenarioError::InvalidRestPercent
    );
}

#[test]
fn weighted_scenario_uses_share_of_final_grade_not_category_weight() {
    let p = weighted_plan(80.0, 85.0, 20.0).unwrap();
    assert!((p.required_percent - 60.0).abs() < 1e-9);
    assert_eq!(p.status, Status::Attainable);
    assert_eq!(
        weighted_plan(90.0, 50.0, 20.0).unwrap().status,
        Status::Impossible
    );
    assert_eq!(
        weighted_plan(50.0, 90.0, 20.0).unwrap().status,
        Status::AlreadyMet
    );
}

#[test]
fn only_matching_unscored_test_titles_for_selected_course_are_candidates() {
    let entries: Vec<Assignment> = serde_json::from_str(r#"[
      {"key":"1","courseId":"math-1","course":"Math","title":"Chapter Quiz","due":"Friday","points":"- / 20 pts","missing":false},
      {"key":"2","courseId":"math-2","course":"Math","title":"Final Exam","due":"","points":"- / 50","missing":false},
      {"key":"3","courseId":"math-1","course":"Math","title":"Test review","due":"","points":"0 / 10","missing":false},
      {"key":"4","courseId":"math-1","course":"Math","title":"Homework","due":"","points":"- / 10","missing":false},
      {"key":"5","courseId":"math-1","course":"Math","title":"Unit Test","due":"","points":"","missing":false}
    ]"#).unwrap();
    let items = classqueue::planner::known_items(&course(), &entries);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Chapter Quiz");
    assert_eq!(items[0].possible_points, Some(20.0));
    assert_eq!(items[1].possible_points, None);
}
