// UI 문구는 모두 여기에 모은다 (나중에 다국어로 빼기 쉽게).
export const ko = {
  appName: "TaskDock",
  dragHint: "끌어서 옮기기",
  resizeHint: "끌어서 높이 조절",

  // 창 (같은 문구가 트레이 메뉴에도 있다: src-tauri/src/strings.rs)
  widget: {
    onTop: "항상 위에 표시",
    dock: "캘린더 옆에 붙이기",
    dockWaiting: "대기 중",
    dockApart: "떼어 둠",
    dockHint:
      "캘린더 위젯(CalendarView)이 있으면 옆에 붙어 따라다닙니다. 끌어서 떼어 낼 수 있고, 옆에 가까이 놓으면 다시 붙습니다.",
    autostart: "Windows 시작 시 자동 실행",
    hide: "위젯 숨기기",
    hideHint: "작업 표시줄 오른쪽의 TaskDock 아이콘을 누르면 다시 보입니다.",
  },

  // 로그인 화면
  auth: {
    welcome: "할 일을 바탕화면에 띄워 둡니다.",
    welcomeSub: "폰에서 쓰는 Google Tasks 목록을 그대로 보여 줍니다.",
    login: "로그인",
    waiting: "브라우저에서 로그인을 마쳐 주세요.",
    waitingSub: "끝나면 이 화면이 자동으로 바뀝니다.",
    cancel: "로그인 취소",
    logout: "로그아웃",
    logoutConfirm: "한 번 더 누르면 로그아웃",
    notConfigured: "로그인 설정이 빠진 빌드입니다.",
    notConfiguredSub: ".env에 OAuth 클라이언트를 넣고 다시 빌드해 주세요 (docs/SETUP.md 2번).",
  },

  // 할 일
  tasks: {
    pickList: "목록 바꾸기",
    refresh: "새로고침",
    menu: "메뉴",
    count: (open: number, due: number) =>
      due ? `${open}개 남음 · 오늘까지 ${due}개` : `${open}개 남음`,
    stale: (time: string) => `${time} 기준`,
    staleHint: "새로 불러오지 못하고 있습니다. 연결되면 자동으로 다시 불러옵니다.",
    empty: "남은 할 일이 없습니다.",
    noLists: "할 일 목록이 없습니다. 폰이나 웹에서 목록을 먼저 만들어 주세요.",
    completed: (n: number) => `완료됨 ${n}`,
    more: (n: number) => `${n}개 더 보기`,
    untitled: "(제목 없음)",
    check: (title: string) => `완료로 표시: ${title}`,
    uncheck: (title: string) => `완료 취소: ${title}`,
    due: (label: string) => `${label}까지`,
    overdue: (label: string) => `${label} 마감`,
    loadFailed: "할 일을 불러오지 못했습니다.",
    retry: "다시 시도",
  },

  backdrop: {
    title: "배경",
    names: {
      dock: "숲 호수 선착장",
      cabin: "눈 덮인 산장",
      lighthouse: "노을 등대",
      city: "밤 도시 옥상",
      plain: "그림 없음",
    },
  },

  // 추가
  add: {
    title: "할 일 추가",
    notes: "메모",
    due: "마감일",
    clearDue: "마감일 지우기",
    submit: "추가",
    cancel: "닫기",
    failed: "추가하지 못함",
    discard: "지우기",
  },

  // 수정·삭제
  edit: {
    open: (title: string) => `고치기: ${title}`,
    title: "제목",
    save: "저장",
    saveAsNew: "새로 추가",
    cancel: "취소",
    remove: "삭제",
    // 문서·채팅에서 배정된 할 일
    assigned: { document: "문서에서 배정됨", space: "채팅에서 배정됨", other: "다른 곳에서 배정됨" },
    removeAssigned: "그래도 삭제",
    assignedWarning: {
      document: "지우면 문서에 있는 할 일도 함께 지워져 다른 사람에게도 보이지 않습니다.",
      space: "지우면 채팅에 있는 할 일도 함께 지워져 다른 사람에게도 보이지 않습니다.",
      other: "지우면 배정한 곳의 할 일도 함께 지워져 다른 사람에게도 보이지 않습니다.",
    },
    removeWith: (n: number) => `하위 ${n}개와 삭제`,
    changed: "그사이 다른 곳에서도 바뀌었습니다. 저장하면 여기 적은 내용으로 바뀝니다.",
    gone: "그사이 다른 곳에서 지워진 할 일입니다. 적은 내용은 새 할 일로 추가할 수 있습니다.",
    failed: "수정하지 못함",
    discard: "버리기",
    removed: "지움",
    removedWith: (n: number) => `하위 ${n}개도 함께 지움`,
    undo: "되돌리기",
  },

  // 알림
  notice: {
    completeFailed: (title: string) => `'${title}' 완료 표시를 저장하지 못해 되돌렸습니다.`,
    uncompleteFailed: (title: string) => `'${title}' 완료 취소를 저장하지 못해 되돌렸습니다.`,
    removeFailed: (title: string) => `'${title}' 삭제를 저장하지 못해 되돌렸습니다.`,
    dismiss: "알림 닫기",
  },

  dates: {
    today: "오늘",
    tomorrow: "내일",
    yesterday: "어제",
    weekdays: ["일", "월", "화", "수", "목", "금", "토"],
    day: (year: number | null, month: number, day: number, weekday: string) =>
      `${year ? `${year}년 ` : ""}${month}월 ${day}일 (${weekday})`,
  },

  // Rust가 돌려주는 오류 코드별 문구
  errors: {
    not_configured: "로그인 설정이 빠진 빌드입니다.",
    signed_out: "로그인이 만료되었거나 권한이 취소되었습니다. 다시 로그인해 주세요.",
    cancelled: "로그인을 취소했습니다.",
    timeout: "로그인 대기 시간이 지났습니다. 다시 시도해 주세요.",
    scope_denied: "할 일(Tasks) 권한에 체크해야 쓸 수 있습니다. 다시 로그인해 주세요.",
    network: "인터넷 연결을 확인해 주세요.",
    store: "Windows 자격 증명 관리자를 쓸 수 없습니다.",
    gone: "다른 곳에서 이미 지워진 할 일입니다.",
    interrupted: "저장됐는지 확인하기 전에 앱이 꺼졌습니다.",
    api: "서버가 요청을 처리하지 못했습니다. 잠시 뒤 다시 시도해 주세요.",
    invalid_input: "입력값이 올바르지 않습니다.",
    other: "알 수 없는 오류가 났습니다.",
  } as Record<string, string>,
  invalidFields: {
    title: "제목을 입력해 주세요.",
    due: "마감일 형식이 올바르지 않습니다.",
  } as Record<string, string>,

  // 개발 빌드에서만 보이는 칸
  dev: {
    title: "개발 도구",
    close: "닫기",
    demo: "예시 데이터로 보기",
    failWrites: "저장 일부러 실패시키기",
    loseReply: "저장 응답만 잃어버리기 (저장은 됨)",
    offline: "인터넷 끊긴 척하기",
    phoneEdit: "폰에서 바꾼 척하기",
    syncNow: "자동 새로고침 지금 하기",
    syncSame: "바뀐 것 없음",
    syncChanged: "바뀐 것이 있어 다시 받음",
    pin: "바탕화면 고정 방식",
    pinAuto: "자동",
    pinMethods: { owner: "① owner", parent: "② parent", bottom: "③ 맨 아래" },
    pinActive: "사용 중",
    pinNone: "고정 안 됨",
    pinLayout: "구조",
    pinFailures: "실패",
    inputMode: "입력 모드",
    on: "켜짐",
    off: "꺼짐",
    token: "토큰",
    verify: "연결 확인",
    verifyOk: (n: number) => `할 일 목록 ${n}개를 읽었습니다.`,
    expire: "만료시키기",
    corrupt: "깨뜨리기",
    tampered: "조작함. '연결 확인'을 눌러 보세요.",
  },
} as const;
