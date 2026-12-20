import assert from "node:assert/strict";
import test from "node:test";
import { isGrades } from "../extension/skyward.mjs";

const grades = "https://skyq.alpinedistrict.org/Student/Grading/StudentSection/FamilyAccess";

for (const page of [grades, `${grades}/General`]) {
  test(`recognizes the Grades list at ${page}`, () => {
    for (const suffix of ["", "/", "?year=current", "#grades", "/?year=current#grades"]) {
      assert.equal(isGrades(page + suffix), true, suffix);
    }
  });
}

test("does not offer sync outside the Alpine class list", () => {
  for (const url of [
    undefined,
    "https://skyq.alpinedistrict.org/Student/Home/FamilyAccess/Home",
    `${grades}/General/Details`,
    `${grades}/GeneralInfo`,
    grades.replace("https:", "http:"),
    grades.replace("skyq.", "other."),
  ]) {
    assert.equal(isGrades(url), false, url);
  }
});
