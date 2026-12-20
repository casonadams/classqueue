export const origin = "https://skyq.alpinedistrict.org";
const familyAccess = `${origin}/Student/Grading/StudentSection/FamilyAccess`;
export const gradesUrls = [familyAccess, `${familyAccess}/General`];

export function isGrades(url) {
  return gradesUrls.includes(url?.split(/[?#]/, 1)[0].replace(/\/$/, ""));
}
