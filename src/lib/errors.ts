import { ko } from "./strings";
import type { GoogleError } from "./types";

/** 명령이 던진 값을 {code, detail}로 맞춘다. */
export function toError(e: unknown): GoogleError {
  const err = e as GoogleError | null;
  return err?.code ? err : { code: "other", detail: String(e) };
}

export function errorText(e: GoogleError): string {
  if (e.code === "invalid_input" && e.detail && ko.invalidFields[e.detail]) {
    return ko.invalidFields[e.detail];
  }
  return ko.errors[e.code] ?? ko.errors.other;
}
