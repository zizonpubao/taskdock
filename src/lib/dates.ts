// 마감일은 "YYYY-MM-DD" 문자열로만 다룬다 (시간대 변환 없음, DECISIONS 2026-12-15).
import { ko } from "./strings";

const pad = (n: number) => String(n).padStart(2, "0");
/** 이 PC 시간대의 날짜. */
export const dateString = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const parse = (s: string) => {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
};

/** 이 PC의 오늘 날짜. */
export const todayString = () => dateString(new Date());

export function addDays(date: string, days: number): string {
  const d = parse(date);
  d.setDate(d.getDate() + days);
  return dateString(d);
}

/** 목록에 보이는 마감일 문구: 어제·오늘·내일, 나머지는 날짜와 요일. 해가 다르면 연도도. */
export function dueLabel(due: string, today: string): string {
  if (due === today) return ko.dates.today;
  if (due === addDays(today, 1)) return ko.dates.tomorrow;
  if (due === addDays(today, -1)) return ko.dates.yesterday;
  const d = parse(due);
  const year = due.slice(0, 4) === today.slice(0, 4) ? null : d.getFullYear();
  return ko.dates.day(year, d.getMonth() + 1, d.getDate(), ko.dates.weekdays[d.getDay()]);
}
