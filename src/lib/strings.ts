// UI 문구는 모두 여기에 모은다 (나중에 다국어로 빼기 쉽게).
export const ko = {
  appName: "TaskDock",
  dragHint: "여기를 잡고 끌어서 옮기기",
  inputPlaceholder: "한글 입력 시험 (Enter로 추가)",
  emptyList: "입력한 내용이 여기에 쌓입니다.",
  pinTitle: "바탕화면 고정 (검증용)",
  pinAuto: "자동",
  pinMethods: {
    owner: "① owner",
    parent: "② parent",
    bottom: "③ 맨 아래",
  },
  pinActive: "사용 중",
  pinNone: "고정 안 됨",
  pinLayout: "바탕화면 구조",
  pinLayoutNames: {
    progman: "Progman (24H2 이후)",
    workerw: "WorkerW (이전)",
  } as Record<string, string>,
  pinNoDesktop: "찾지 못함",
  pinFailures: "실패",
  inputMode: "입력 모드",
  on: "켜짐",
  off: "꺼짐",
} as const;
