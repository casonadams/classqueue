use classqueue::automatic::forecast;
use classqueue::model::{Assignment, Course, Lane, Progress};

fn course(json: &str) -> Course {
    serde_json::from_str(json).unwrap()
}

fn assignments(json: &str) -> Vec<Assignment> {
    serde_json::from_str(json).unwrap()
}

#[test]
fn points_forecast_finds_fewest_items_and_test_average() {
    let course = course(
        r#"{"name":"Math","grade":"B","percent":"80%","categories":[{"name":"Work","earned":80,"possible":100,"weight":null}]}"#,
    );
    let entries = assignments(
        r#"[
        {"key":"a","course":"Math","category":"Work","title":"Essay","due":"","points":"- / 20","missing":false},
        {"key":"b","course":"Math","category":"Work","title":"Quiz 1","due":"","points":"- / 10","missing":false},
        {"key":"c","course":"Other","category":"Work","title":"Other","due":"","points":"- / 500","missing":false}
    ]"#,
    );
    let result = forecast(&course, &entries, &Progress::new(), 75.0).unwrap();
    assert_eq!(result.minimum, Some(vec!["Essay".into()]));
    assert!((result.tests_needed.unwrap() - 175.0).abs() < 1e-8);
    assert!(result.assumptions.contains("zero"));
}

#[test]
fn weighted_forecast_accounts_for_category_denominators() {
    let course = course(
        r#"{"name":"Math","grade":"B","percent":"80%","categories":[
        {"name":"Work","earned":80,"possible":100,"weight":50},
        {"name":"Tests","earned":40,"possible":50,"weight":50}]}"#,
    );
    let entries = assignments(
        r#"[
        {"key":"a","course":"Math","category":"Work","title":"Essay","due":"","points":"- / 20","missing":false},
        {"key":"b","course":"Math","category":"Tests","title":"Quiz 1","due":"","points":"- / 10","missing":false}
    ]"#,
    );
    let result = forecast(&course, &entries, &Progress::new(), 75.0).unwrap();
    assert_eq!(result.minimum.as_ref().unwrap().len(), 1);
    assert!((result.tests_needed.unwrap() - 100.0).abs() < 1e-8);
    assert!(result.assumptions.contains("Weighted"));
}

#[test]
fn missing_zero_is_already_in_totals_and_turned_in_is_not_selected() {
    let course = course(
        r#"{"name":"Math","grade":"C","percent":"70%","categories":[{"name":"Work","earned":70,"possible":100,"weight":null}]}"#,
    );
    let entries = assignments(
        r#"[
        {"key":"a","course":"Math","category":"Work","title":"Missing","due":"","points":"0 / 20","missing":true},
        {"key":"b","course":"Math","category":"Work","title":"Turned in","due":"","points":"- / 10","missing":false}
    ]"#,
    );
    let mut progress = Progress::new();
    progress.insert("b".into(), Lane::TurnedIn);
    let result = forecast(&course, &entries, &progress, 80.0).unwrap();
    assert_eq!(result.minimum, Some(vec!["Missing".into()]));
    assert_eq!(result.tests_needed, None);
    assert_eq!(
        forecast(&course, &entries, &progress, 90.0)
            .unwrap()
            .minimum,
        None
    );
}

#[test]
fn rejects_unreconciled_or_incomplete_data() {
    let mismatch = course(
        r#"{"name":"Math","grade":"B","percent":"82%","categories":[{"name":"Work","earned":70,"possible":100,"weight":null}]}"#,
    );
    assert!(forecast(&mismatch, &[], &Progress::new(), 90.0).is_err());
    let mixed = course(
        r#"{"name":"Math","grade":"B","percent":"80%","categories":[{"name":"Work","earned":80,"possible":100,"weight":50},{"name":"Tests","earned":80,"possible":100,"weight":null}]}"#,
    );
    assert!(forecast(&mixed, &[], &Progress::new(), 90.0).is_err());
    let valid = course(
        r#"{"name":"Math","grade":"B","percent":"80%","categories":[{"name":"Work","earned":80,"possible":100,"weight":null}]}"#,
    );
    let unknown = assignments(
        r#"[{"key":"a","course":"Math","category":"Work","title":"Quiz","due":"","points":"- / --","missing":false}]"#,
    );
    assert!(forecast(&valid, &unknown, &Progress::new(), 90.0).is_err());
    assert!(forecast(&valid, &[], &Progress::new(), f64::NAN).is_err());
}

#[test]
fn zero_weight_tests_cannot_raise_grade() {
    let course = course(
        r#"{"name":"Math","grade":"B","percent":"80%","categories":[{"name":"Work","earned":80,"possible":100,"weight":100},{"name":"Tests","earned":5,"possible":10,"weight":0}]}"#,
    );
    let entries = assignments(
        r#"[{"key":"q","course":"Math","category":"Tests","title":"Quiz","due":"","points":"- / 10","missing":false}]"#,
    );
    let result = forecast(&course, &entries, &Progress::new(), 90.0).unwrap();
    assert_eq!(result.minimum, None);
    assert!(result.tests_needed.unwrap().is_infinite());
}
