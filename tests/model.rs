use classqueue::model::{
    Assignment, Course, Lane, Progress, actionable, class_assignments, display_points,
    recommendation,
};

#[test]
fn focusing_a_class_excludes_other_classes_from_the_recommendation() {
    let entries: Vec<Assignment> = serde_json::from_str(
        r#"[
        {"key":"a","course":"Science","courseId":"S1","title":"Essay","due":"","points":"0 / 10","missing":true},
        {"key":"b","course":"Science","courseId":"S2","title":"Lab","due":"","points":"- / 10","missing":true}
    ]"#,
    )
    .unwrap();
    let visible = class_assignments(&entries, Some("S2"));
    assert_eq!(
        recommendation(visible, &Progress::new()).unwrap().title,
        "Lab"
    );
    assert!(class_assignments(&entries, Some("Math")).is_empty());
    assert_eq!(class_assignments(&entries, None).len(), 2);
}

#[test]
fn prioritizes_started_work_and_never_recommends_turned_in_work() {
    let entries: Vec<Assignment> = serde_json::from_str(
        r#"[
        {"key":"a","title":"A","due":"","points":"- / 10","missing":true},
        {"key":"b","title":"B","due":"","points":"- / 10","missing":true},
        {"key":"c","title":"C","due":"","points":"0 / 10","missing":false}
    ]"#,
    )
    .unwrap();
    let mut progress = Progress::new();
    assert_eq!(recommendation(&entries, &progress).unwrap().key, "a");
    assert!(!actionable(&entries[2], &progress));
    progress.insert("b".into(), Lane::Working);
    assert_eq!(recommendation(&entries, &progress).unwrap().key, "b");
    progress.insert("b".into(), Lane::TurnedIn);
    progress.insert("a".into(), Lane::TurnedIn);
    assert!(recommendation(&entries, &progress).is_none());
}

#[test]
fn grade_badges_use_one_mark_without_changing_reported_precision() {
    for (raw, expected) in [
        ("D minus\nD-", "D-"),
        ("A plus A+", "A+"),
        ("C+", "C+"),
        ("B", "B"),
        ("Not graded", "Not graded"),
        ("", ""),
    ] {
        let course: Course = serde_json::from_value(serde_json::json!({
            "name": "Art", "grade": raw, "percent": "60.69 %"
        }))
        .unwrap();
        assert_eq!(course.grade_label(), expected);
        assert_eq!(course.percent_label(), "60.69%");
    }
}

#[test]
fn distinguishes_zero_absence_and_known_maximum() {
    for (input, expected) in [
        ("0 / 10", "0 / 10 pts"),
        ("- / 10", "10 pts possible"),
        ("7.5 / 1,000", "7.5 / 1000 pts"),
        ("8 / 10 Points", "8 / 10 pts"),
        ("", "Points possible unknown"),
        ("8 / --", "Points possible unknown"),
    ] {
        assert_eq!(display_points(input), expected);
    }
}
