import assert from "node:assert/strict";
import test from "node:test";
import { mergeReports } from "../extension/reports.mjs";

test("partial sync keeps missed grades, replaces updated work and excludes other students", () => {
  const previous = {
    courses: [{ courseId: "1", grade: "B" }, { courseId: "2", grade: "C" }, { courseId: "3" }],
    assignments: [{ courseId: "1", title: "Quiz" }, { courseId: "2", title: "Old" }, { courseId: "3" }],
  };
  const pending = [{ courseId: "1", name: "Art" }, { courseId: "4", name: "Biology" }];
  const snapshot = {
    courses: [{ courseId: "2", grade: "A" }],
    assignments: [{ courseId: "2", title: "Essay" }],
    pending,
  };
  assert.deepEqual(mergeReports({ ids: ["1", "2", "4"], snapshot }, previous), {
    courses: [{ courseId: "1", grade: "B" }, { courseId: "2", grade: "A" }],
    assignments: [{ courseId: "2", title: "Essay" }, { courseId: "1", title: "Quiz" }],
    pending,
  });
});

test("retry restores roster order without duplicating or losing completed classes", () => {
  const previous = {
    courses: [{ courseId: "2" }], assignments: [{ courseId: "2", title: "Essay" }],
    pending: [{ courseId: "1", name: "Art" }],
  };
  const snapshot = {
    courses: [{ courseId: "1" }], assignments: [{ courseId: "1", title: "Quiz" }], pending: [],
  };
  assert.deepEqual(mergeReports({ ids: ["1", "2"], snapshot }, previous), {
    courses: [{ courseId: "1" }, { courseId: "2" }],
    assignments: [{ courseId: "1", title: "Quiz" }, { courseId: "2", title: "Essay" }],
    pending: [],
  });
});
