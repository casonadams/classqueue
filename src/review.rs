use crate::model::{Assignment, Course, Progress, actionable};
use crate::{Dashboard, MINT, PAPER, SUBTLE, SURFACE, action, link, queue::details};
use nsh_base::button;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

pub fn classes(courses: &[Course], ui: Dashboard) -> View {
    view()
        .gap_3()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text("Choose a class")
                        .text_xl()
                        .font_weight(FontWeight::BOLD),
                )
                .child(link("Cancel", move || ui.choosing.set(false))),
        )
        .child(action("All classes", move || ui.select(None)))
        .child(course_list(courses, ui))
}

pub fn grades(courses: &[Course], ui: Dashboard) -> View {
    view().child((!courses.is_empty()).then(|| {
        view()
            .gap_2()
            .child(text("Your classes").text_lg().font_weight(FontWeight::BOLD))
            .child(
                text("Pick a class to set a goal or check a score.")
                    .text_sm()
                    .text_color(rgb(SUBTLE)),
            )
            .child(course_list(courses, ui))
    }))
}

fn grade_ring(grade: &str, percent: &str) -> View {
    let color = match grade.as_bytes().first() {
        Some(b'A') => MINT,
        Some(b'B') => 0x83d5ff,
        Some(b'C') => 0xbdb2ff,
        Some(b'D') => 0xffc48e,
        Some(b'F') => 0xff9cb0,
        _ => SUBTLE,
    };
    let value = percent
        .trim_end_matches('%')
        .parse::<f32>()
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);
    let ring = ImageSrc::svg_markup(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 44 44" fill="none" stroke-width="3">
          <circle cx="22" cy="22" r="20" stroke="#37415b" fill="#141a2b"/>
          <circle cx="22" cy="22" r="20" stroke="#{color:06x}" pathLength="100" stroke-dasharray="{value} 100" stroke-linecap="round" transform="rotate(-90 22 22)"/>
        </svg>"##
    ));
    view()
        .size(px(44.0))
        .flex_none()
        .items_center()
        .justify_center()
        .child(
            image(ring)
                .absolute()
                .inset_0()
                .accessibility_elements_hidden(true),
        )
        .child(
            text(grade.to_owned())
                .text_base()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color)),
        )
}

fn course_list(courses: &[Course], ui: Dashboard) -> View {
    view().gap_2().child(
        courses
            .iter()
            .map(|course| {
                let scope = course.scope().to_owned();
                let grade = course.grade_label();
                let percent = course.percent_label();
                let long_mark = grade.chars().count() > 2;
                let badge = if grade.is_empty() || long_mark {
                    "-"
                } else {
                    grade
                };
                button()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .p_3()
                    .bg(rgb(SURFACE))
                    .rounded(px(16.0))
                    .on_press(move || ui.select(Some(&scope)))
                    .child(grade_ring(badge, &percent))
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.0))
                            .pl_1()
                            .child(
                                text(course.name.clone())
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(PAPER)),
                            )
                            .child(
                                long_mark.then(|| {
                                    text(grade.to_owned()).text_sm().text_color(rgb(SUBTLE))
                                }),
                            ),
                    )
                    .child(text(percent).text_sm().text_color(rgb(PAPER)))
                    .child(image("./icons/chevron.svg").size(px(14.0)))
            })
            .collect::<Vec<_>>(),
    )
}

pub fn scored(entries: &[Assignment], state: &Progress, show: Signal<bool>) -> View {
    let graded = || entries.iter().filter(|entry| !actionable(entry, state));
    let count = graded().count();
    let expanded = show.get();
    view().child((count > 0).then(|| {
        let label = if expanded {
            "Hide graded work"
        } else {
            "Review graded work"
        };
        view()
            .gap_2()
            .child(action(format!("{label}  ({count})"), move || {
                show.update(|open| *open = !*open)
            }))
            .child(expanded.then(|| {
                view()
                    .gap_2()
                    .child(
                        text("A zero is a score. Check with your teacher before redoing work.")
                            .text_sm()
                            .text_color(rgb(SUBTLE)),
                    )
                    .child(
                        graded()
                            .map(|entry| {
                                view()
                                    .bg(rgb(SURFACE))
                                    .rounded(px(12.0))
                                    .p_3()
                                    .gap_1()
                                    .child(text(entry.title.clone()).font_weight(FontWeight::BOLD))
                                    .child(text(details(entry)).text_sm().text_color(rgb(SUBTLE)))
                            })
                            .collect::<Vec<_>>(),
                    )
            }))
    }))
}
