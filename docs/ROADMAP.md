# 로드맵

상태: ⬜ 시작 전 · 🔄 진행 중 · ✅ 완료. 각 단계는 별도 Claude 세션에서 진행한다.
단계가 끝나면 그 세션이 이 문서의 상태와 메모를 갱신한다.

| 단계 | 상태 | 내용 | 끝났다고 보는 기준 |
|---|---|---|---|
| 0. 준비 | ✅ | 프로젝트 뼈대, 문서, git, 개발 환경, 구글 클라우드 설정 | `npm run tauri dev`로 창이 뜨고 `.env`가 준비됨 |
| 1. 바탕화면 고정 검증 | ✅ | 투명·테두리 없는 창 + 바탕화면 고정 방식 비교 | 이 PC에서 Win+D 후에도 남아 있고, 입력창에 한글 입력이 됨 |
| 2. 인증 | ✅ | 루프백 + PKCE 로그인, keyring 저장, 자동 갱신 | 로그인 후 재시작해도 로그인 상태 유지 |
| 3. Tasks API | ✅ | Rust로 목록·할 일 조회, 추가, 완료/취소, 401이면 갱신 후 재시도 | 개발용 명령으로 실제 데이터 주고받기 |
| 4. UI | ✅ | 캘린더 위젯과 어울리는 화면, 목록 선택, 추가·체크, 즉시 반영 + 실패 시 되돌리기 | 매일 쓸 만함 |
| 5. 동기화 | ⬜ | 주기 동기화(`updatedMin`), 수동 새로고침, 절전 해제·네트워크 재연결 시 새로고침 | 폰에서 바꾼 내용이 몇 분 안에 반영 |
| 6. 창·트레이 | ⬜ | 위치·크기 저장(멀티 모니터·DPI), 항상 위 전환, 트레이, 자동 실행, 중복 실행 방지 | 재부팅해도 같은 자리에 뜸 |
| 6b. 캘린더 도킹 | ⬜ | CalendarView 창을 찾아 오른쪽에 자동으로 붙고, 움직이면 따라감 (켜고 끌 수 있게) | 캘린더를 옮기면 따라오고, 캘린더가 없으면 일반 모드 |
| 7. 직접 써 보기 | ⬜ | 1~2주 사용, 로그 확인, 불편 사항 정리 | 개선 목록 작성 |
| 8. 배포 준비 | ⬜ | NSIS 설치 파일, 자동 업데이트(서명 키), 코드 서명, Win10 테스트, 개인정보처리방침, OAuth 심사 | 남의 PC에 설치해도 동작 |

의존 관계: 1과 2는 서로 독립적이다(2는 `.env` 필요). 3은 2 다음, 4는 1·3 다음, 5·6은 4 다음, 6b는 1·6 다음.

## 단계별 메모

### 0. 준비
- Tauri v2 + SvelteKit(adapter-static) + TS 템플릿으로 생성. 앱 이름 `TaskDock`, identifier `com.taskdock.widget` (**가칭**, 공개 배포 전에 확정. DECISIONS 참고).
- 2026-12-15: Rust 1.100.1(stable-msvc) + VS Build Tools 2022 설치, `cargo build` 성공(첫 빌드 약 7분). 경로의 한글·`[]` 문제 없음.
- 2026-12-15 (2단계 세션): Google Cloud 설정과 원래 프로젝트 폴더의 `.env` 작성 완료 → 0단계 끝.
  - 동의 화면 "데이터 액세스"에 Tasks 범위 등록은 콘솔 오류("범위 데이터를 업데이트하는 중에 오류 발생")로 **못 함**. 로그인에는 필요 없고, OAuth 심사(8단계) 전에 다시 등록해야 함.
  - 게시 상태(테스트/프로덕션)는 사용자 콘솔 상태를 따름. **테스트 상태면 refresh token이 7일 뒤 만료**되어 자동 로그아웃됨(정상 동작). 8단계 전에 프로덕션 전환 확인.
  - PowerShell 5.1에서 현재 폴더 이름에 `[]`가 있으면 `Copy-Item -LiteralPath a -Destination b`의 상대 경로 b가 깨짐. 절대 경로를 쓰거나 다른 셸로.

### 1. 바탕화면 고정 검증

#### 출발점 (조사 내용)
설치된 캘린더 위젯(프로세스 `CalendarView`, WPF)을 조사한 결과 (2026-12-15):
- 최상위 창이며 **parent는 없고, owner가 바탕화면 아이콘 목록 창 `SysListView32`** (Progman 또는 WorkerW 아래 `SHELLDLL_DefView`의 자식).
- 확장 스타일 `0x08080180` = `WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_WINDOWEDGE`.
- 즉 **SetParent가 아니라 owner를 바탕화면으로 지정하는 방식**이고, 이 PC(build 26300)에서 Win+D에도 살아남는다.
- 그래서 시험 순서: ① owner 방식(`SetWindowLongPtr(GWLP_HWNDPARENT, SysListView32)`) → ② WorkerW/Progman에 SetParent (24H2 이후 구조와 이전 구조 모두) → ③ 맨 아래 z-order 유지 방식.
- 꼭 확인할 것: Win+D, 탐색기 재시작(explorer.exe가 다시 뜨면 owner가 사라짐 → `TaskbarCreated` 메시지로 다시 붙이기), 투명 배경 유지, 클릭·드래그·**한글 IME 입력**, 바탕화면 아이콘과 겹칠 때.
- `WS_EX_NOACTIVATE`를 쓰면 입력창에 포커스가 안 갈 수 있으니, 입력할 때만 해제하는 방식도 고려.

#### 결과 (2026-12-15, Windows 11 build 26300에서 사용자와 직접 확인)
- **채택: ① owner 방식.** 기본은 ① → ② → ③ 순서로 시도하고 실패하면 다음으로 넘어감(`src-tauri/src/desktop/`).
  환경 변수 `TASKDOCK_PIN=owner|parent|bottom`으로 시작 방식을 고를 수 있고, 검증 화면 아래 버튼으로 실행 중에 바꿀 수 있음.
- 창 설정: 360×700, 테두리 없음, 투명, 그림자 없음, 작업 표시줄 숨김, 크기 고정. 확장 스타일에 `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`를 서브클래스(`WM_STYLECHANGING`)로 강제(tao가 스타일을 덮어써도 유지).
- 방식별 시험 결과:

| 확인 항목 | ① owner | ② parent (Progman 자식) | ③ 맨 아래 z-order |
|---|---|---|---|
| Win+D 후 남음 | ✅ | ✅ | ❌ (다른 창 뒤로 숨고 Win+D 때 가려짐) |
| 투명 배경 | ✅ | ✅ | ✅ |
| 클릭·드래그 | ✅ | ✅ | ✅ |
| 한글 IME 입력 | ✅ | ✅ | (확인 안 함) |
| 바탕화면 아이콘 위에 그려지고 클릭 받음 | ✅ | (확인 안 함) | — |
| 탐색기 재시작 | ✅ 창 유지, 새 SysListView32로 자동 재연결 | ❌ **위젯 창이 탐색기와 함께 파괴됨** (프로세스만 남음) | — |

- 입력: 평소엔 `WS_EX_NOACTIVATE`라 클릭해도 앞으로 튀어나오지 않음. 입력창 `pointerdown` 때 `desktop_input_mode(true)`로 NOACTIVATE를 빼고 포커스, `blur` 때 다시 걸고 바탕화면 바로 위로 내림. 이 방식으로 한글 조합·확정 모두 정상.
- 재연결: `TaskbarCreated` 메시지 + 1초마다 바탕화면 창(DefView 부모·SysListView32 핸들) 비교. 바뀌었거나 owner/parent가 죽었으면 다시 붙임. 실제 재시작 때는 감시 루프가 먼저 감지해 다시 붙였고 `TaskbarCreated`는 그 뒤에 도착.
- 참고: 설치된 캘린더 위젯은 탐색기 재시작 후 죽은 owner를 그대로 들고 있음(다시 붙이지 않음). 6b 도킹 때 캘린더 창 상태가 이상할 수 있음을 염두.

#### 남은 한계 / 다음 단계에 넘길 것
- ② 방식은 탐색기 재시작 시 창이 사라짐. ①이 실패할 때만 쓰이는 대체 경로라 지금은 두지만, 쓰게 된다면 메인 창을 다시 만드는 처리가 필요.
- ③ 방식은 Win+D에 살아남지 못함. "고정이 전혀 안 되는 환경에서도 일단 보이게" 하는 마지막 대체 경로일 뿐.
- 24H2 이전 구조(WorkerW가 DefView를 품는 경우)는 찾는 코드만 있고 실제로 시험하지 못함 → 8단계 Win10 테스트 때 확인.
- 멀티 모니터·DPI 배율이 다른 모니터로 옮길 때는 아직 확인 안 함 (6단계).
- 창 위치는 아직 저장하지 않음 (6단계). 실행할 때마다 기본 위치에 뜸.
- 검증용 화면(방식 전환 버튼·상태 표시)은 4단계 UI에서 걷어내거나 개발용 메뉴로 옮김. 고정 상태는 `desktop-status` 이벤트와 `desktop_status` 명령으로 받을 수 있음.
- 로그는 아직 `eprintln!`(개발 콘솔)만. 로그 파일은 이후 단계에서.

### 2. 인증

#### 구현 (2026-12-15)
- 코드: `src-tauri/src/google/` — 공통 `config`(클라이언트·엔드포인트·scope) · `auth`(로그인·갱신·로그아웃) · `loopback`(리디렉션 수신) · `store`(자격 증명 관리자) · `http`(`Api`: 토큰 부착 + 401이면 갱신 후 1회 재시도) · `error`(`GoogleError`, 프런트엔 `{code, detail}`만), API별 `tasks`(지금은 목록 개수만, 3단계에서 채움).
- 로그인: `127.0.0.1:<OS가 고른 포트>/` 루프백 + PKCE(S256) + `state` 확인, `access_type=offline&prompt=consent`. 시스템 브라우저는 `tauri-plugin-opener`로 Rust에서 연다. 5분 안에 안 끝나면 시간 초과, `auth_cancel`로 취소 가능.
- 동의 화면에서 Tasks 권한 체크를 해제하면 받은 토큰을 바로 revoke하고 `scope_denied`.
- 저장: 자격 증명 관리자 일반 자격 증명 `com.taskdock.widget/google`(persistence Local)에 `{refresh_token, scope}` JSON. access token은 메모리만. 로그에는 토큰을 쓰지 않음(`[auth] ...` 이벤트·오류 코드만).
- 갱신: 만료 60초 전부터 쓰기 전에 갱신, 동시에 여러 번 나가지 않게 tokio Mutex로 직렬화. `invalid_grant`면 저장 항목 삭제 + 로그아웃 + `auth-status` 이벤트(`error.code = "signed_out"`). 네트워크 오류는 로그인 유지.
- 시작 시: 자격 증명이 있으면 바로 "로그인됨"으로 표시하고, 백그라운드에서 한 번 갱신해 유효한지 확인(취소됐으면 로그아웃으로 바뀜).
- 로그아웃: 로컬 항목 삭제 후 구글 revoke는 백그라운드(실패해도 로컬은 로그아웃).
- OAuth 클라이언트 값: `src-tauri/build.rs`가 환경 변수 또는 `.env`(저장소 루트에서 위로, 본 프로젝트 폴더까지 — worktree 대응)를 읽어 컴파일 시 포함. 없으면 경고만 내고 로그인 꺼진 채 빌드.
- 프런트에 노출된 것: 명령 `auth_status`·`auth_login`·`auth_cancel`·`auth_logout`·`auth_verify`(목록 개수), 개발 빌드만 `auth_debug_tamper(mode: "expire"|"corrupt")`. 이벤트 `auth-status` = `{state: signed_out|signing_in|signed_in, configured, error}`. 토큰은 넘기지 않음.
- 문구: 프런트 `src/lib/strings.ts`(auth*), Rust `src-tauri/src/strings.rs`(브라우저 로그인 완료 페이지).
- 크레이트: `reqwest` 0.13(native-tls), `keyring-core` + `windows-native-keyring-store`, `sha2`, `base64`, `getrandom`, `tokio`(net·time·sync).

#### 시험 결과 (Windows 11 build 26300, 사용자와 직접 확인)
| 항목 | 결과 |
|---|---|
| 로그인(브라우저 → "확인되지 않은 앱" → 고급 → 이동 → 동의) 후 "로그인됨", 연결 확인으로 목록 개수 읽힘 | ✅ |
| 앱 종료 후 재시작 → 로그인 버튼 없이 "로그인됨", 시작 시 갱신 성공 | ✅ (완료 기준) |
| "토큰 만료" 후 연결 확인 → 미리 갱신 | ✅ |
| "토큰 깨기" 후 연결 확인 → 401 → 갱신 → 재시도 성공 | ✅ |
| 구글 계정에서 TaskDock 연결 삭제 → 다음 갱신이 `invalid_grant` → 자동 로그아웃 + 안내 문구 | ✅ |
| 로그아웃 → 자격 증명 관리자 항목 삭제(`cmdkey /list` 확인) | ✅ |
| 단위 테스트: PKCE(RFC 7636 예시값), 리디렉션 파싱(state 불일치·favicon 무시, access_denied) | ✅ `cargo test --lib` |

#### 남은 한계 / 다음 단계에 넘길 것
- 계정 이메일을 표시하지 않음(Tasks 권한만 요청하므로 알 수 없음). 필요하면 `openid email` 추가 검토 (DECISIONS 참고).
- 로그인 대기 중 사용자가 브라우저 탭을 닫으면 5분 시간 초과 또는 "취소" 버튼으로만 끝남.
- 시간 초과·브라우저 열기 실패·`scope_denied` 경로는 코드만 있고 직접 시험하지 않음.
- 오프라인 상태에서 시작 → 로그인 유지되는지(네트워크 오류 시 로그아웃 안 함)는 코드상 처리만 하고 직접 시험하지 않음 → 5단계(네트워크 재연결) 때 함께 확인.
- 3단계: `google::http::Api`의 `get`/`send`를 쓰면 토큰 부착·401 재시도가 자동. `tasks.rs`에 조회·추가·완료를 채우면 됨. `auth_verify`·개발용 버튼은 4단계 UI에서 걷어내거나 개발 메뉴로.
- 로그는 아직 `eprintln!`(개발 콘솔)뿐. 로그 파일로 옮길 때도 토큰·secret이 섞이지 않게 유지.
- identifier(`com.taskdock.widget`, 가칭)를 바꾸면 자격 증명 항목 이름도 바뀌어 한 번 다시 로그인해야 함.

### 3. Tasks API

#### 구현 (2026-12-15~16)
- 코드: `src-tauri/src/google/tasks.rs`. 호출은 모두 `http::Api`(`get`/`send`)를 거침 → 토큰 부착·만료 전 갱신·401 재시도는 2단계 코드 그대로. `http.rs`는 손대지 않음(PATCH도 `send(Method::PATCH, …)`로 충분).
- 함수: `list_task_lists`(목록 전부), `list_tasks(list_id, ListOptions)`(페이지 `nextPageToken`을 끝까지 넘김, 상한 100페이지), `insert_task(list_id, NewTask)`(목록 맨 위·최상위), `set_completed(list_id, task_id, bool)`.
- `ListOptions { show_completed, show_hidden, show_deleted, updated_min }` — 4단계(완료 접어 보기)·5단계(`updatedMin` 동기화)용으로 열어 둠.
- 프런트 타입: `TaskList {id, title, updated}`, `Task {id, title, notes, due, completed, completed_at, parent, position, updated, hidden, deleted}`(snake_case). `due`는 `"YYYY-MM-DD"`, 시각은 RFC3339(UTC) 그대로. 할 일은 상위(position 순) → 그 하위 순으로 정렬해서 보냄.
- 명령(정식, 4단계에서도 그대로 씀): `tasks_lists`, `tasks_list(listId, showCompleted?, showHidden?, showDeleted?, updatedMin?)` — 생략 시 완료·숨김 포함/삭제 제외, `tasks_add(listId, title, notes?, due?)`, `tasks_set_completed(listId, taskId, completed)`. 모두 성공 시 바뀐 데이터를 돌려줌.
- 오류: 빈 제목·잘못된 날짜는 요청 전에 `GoogleError::InvalidInput`(code `invalid_input`, detail `title`/`due`). 나머지는 2단계의 `{code, detail}` 그대로.
- `auth_verify`(연결 확인)는 `list_task_lists`를 써서 개수만 셈(이전 `count_task_lists` 대체).
- 검증 화면: 1·2단계 칸 아래에 "할 일 API (검증용)" 칸(목록 고르기·새로고침·완료 항목 포함·추가 폼·체크·완료됨 접기). 창 높이가 모자라 1단계 "바탕화면 고정" 칸은 접히는 `<details>`로 바꾸고 카드 전체를 스크롤되게 함. 입력창이 여러 개라 `endInput`은 다른 입력창(`input.text`)으로 옮겨 갈 때 입력 모드를 끄지 않음.
- 문구: `src/lib/strings.ts`(tasks*, `invalid_input`). Rust 쪽 새 사용자 문구는 없음.
- 단위 테스트(`cargo test --lib`, 이 단계 11개): 응답 JSON 파싱(빈 페이지·빈 메모·완료 아닌데 completed 있는 경우), 마감일 변환·날짜 검증(윤년 등), 추가 본문, 완료 취소 본문(`completed: null`), URL 인코딩·쿼리, 상위/하위 정렬.

#### 시험 결과 (Windows 11 build 26300, 사용자와 직접 확인, 2026-12-16)
| 항목 | 결과 |
|---|---|
| 재부팅 후 다시 로그인 → 목록 자동 조회, 드롭다운에 실제 목록, 진행/완료 개수·마감일 표시 | ✅ |
| 위젯에서 할 일 추가(제목·메모·마감일) → 폰/웹 Google Tasks에 나타남 | ✅ |
| 위젯에서 완료 체크 → 앱에서 완료로 사라짐, 체크 해제 → 다시 나타남 | ✅ |
| 빈 제목으로 추가 시 안내 문구 | (직접 시험 안 함, 단위 테스트만) |
| clippy `--all-targets` 경고 0, `cargo test --lib` 16개, `npm run check` 0 오류 | ✅ |

#### 남은 한계 / 다음 단계에 넘길 것
- 수정(제목·메모·마감일 바꾸기)·삭제·순서 바꾸기·하위 할 일 추가는 없음(MVP 이후). 삭제가 없어서 시험용 할 일은 앱에서 지워야 함.
- 화면은 검증용. 체크는 서버 응답을 받은 뒤 반영되고 실패하면 체크박스만 되돌림 → 4단계에서 "즉시 반영 + 실패 시 되돌리기"로 제대로.
- 4단계 디자인은 **pixelcore**를 활용해 달라는 사용자 요청이 있음(DECISIONS 2026-12-16). 무엇인지 4단계 시작 때 사용자에게 확인할 것.
- 4단계: 1·2·3단계 검증 칸(IME 시험 입력창, 고정 방식 버튼, 토큰 조작 버튼, 할 일 API 칸)은 걷어내거나 개발 메뉴로. 명령 4개와 `Task` 타입은 그대로 쓰면 됨. 완료 항목 접어 보기는 `showCompleted`+`showHidden`을 켜고 프런트에서 `completed`로 나누면 됨(검증 화면이 그렇게 함).
- 5단계: `tasks_list`에 `updatedMin`(RFC3339)·`showDeleted: true`를 주면 바뀐 것과 삭제된 것(`deleted: true`)만 옴. 이때도 `showHidden`을 켜야 폰에서 완료한 항목이 빠지지 않음. 지금은 매번 목록 전체를 다시 받음.
- 목록이 아주 길면(수천 개) 한 번에 다 받음. 실제로 문제 되면 5단계에서 증분 동기화로 해결.
- 마감일은 날짜 문자열을 그대로 쓰므로 시간대 변환 문제는 없지만, 웹 앱에서 시간까지 넣은 마감(캘린더 연동 등)은 API가 날짜만 주므로 날짜만 보임.
- 캘린더 위젯 옆 자동 도킹은 6b단계(6단계 다음) 몫. 지금은 위젯을 끌어서 옆에 두는 수동 배치뿐.

### 4. UI

#### 구현 (2026-12-16~17)
- 화면: `src/routes/+page.svelte`가 `src/lib/components/`의 조각을 조립. `Header`(목록 고르기·새로고침·⋯ 메뉴) · `AddForm` · `TaskPanel`/`TaskRow` · `SignIn`(로그인 안 됨·로그인 중·오류) · `Backdrop` · `DevPanel`.
- 상태: `src/lib/tasks.svelte.ts`의 `store`. 서버에서 받은 값은 그대로 두고 저장 중인 변경(체크는 `#want`, 추가는 `drafts`)만 겹쳐 보여 준다. 실패하면 겹친 것만 걷어내므로 새로고침과 겹쳐도 꼬이지 않는다.
- 체크: 바로 반영하고 0.7초 제자리에 둔 뒤 완료로 옮김. 실패하면 원래대로 + 알림.
- 추가: 바로 목록에 보임. 실패하면 목록에서 빼고 "다시 시도/지우기"를 보여 줌(적은 내용은 남음).
- 입력: 제목·메모·날짜 칸을 누를 때 `desktop_input_mode(true)`, 포커스가 폼 전체를 벗어나면 `false`. Esc로 닫기.
- 기억하는 것(웹뷰 localStorage, 실제 위치는 AppData의 WebView2 폴더): `taskdock.listId`(고른 목록), `taskdock.showDone`(완료 펼침), `taskdock.backdrop`(배경).
- 배경: 네 장(선착장·산장·등대·도시) + 그림 없음. `src/lib/backdrops.svelte.ts`. 그림의 한 점은 항상 화면 픽셀의 정수배. 원본과 다시 그리는 법, 더하는 법은 `art/backdrops/README.md`.
- 검증용 칸은 걷어내고 ⋯ → "개발 도구"(개발 빌드만)로 옮김: 예시 데이터, 저장 실패시키기, 고정 방식, 토큰 조작.
- 예시 데이터(`src/lib/demo.ts`)는 개발 빌드만. `npm run dev`로 브라우저에서 열어도 나옴 → 캡처는 이걸로 찍는다.
- Rust는 바꾸지 않음.

#### 시험 결과
| 항목 | 결과 |
|---|---|
| 실제 위젯: 한글 입력, 추가, 체크·해제, 실패 시 되돌리기, Win+D (사용자 확인, 12-16) | ✅ |
| 배경 네 장과 고르기 화면 (사용자 확인, 12-17) | ✅ |
| 예시 데이터: 빠른 체크/해제, 추가 실패 → 다시 시도, 저장 중 새로고침·목록 전환, 빈 목록, 로그아웃 2단 확인 | ✅ |
| 배경 고른 뒤 새로고침해도 유지, 저장값이 잘못되면 선착장으로 | ✅ |
| 화면 배율 125 %에서 도트 크기 고름 | ✅ |
| `npm run check` 0 오류 0 경고, clippy `--all-targets` 경고 0, `cargo test --lib` 16개, 배포 번들에 예시 데이터 없음 | ✅ |
| 로그인 중·로그인 오류·로그인 설정 없음·불러오기 실패 화면 (브라우저에서 상태만 흉내 내 확인) | ✅ |
| 새 화면에서 실제 브라우저 로그인 전체 흐름, 다른 화면 배율 | (직접 시험 안 함) |

#### 남은 한계 / 다음 단계에 넘길 것
- 5단계: 새로고침은 시작할 때와 버튼을 누를 때뿐. 주기 새로고침은 `store.refresh()`를 부르면 되고, 저장 중인 변경은 겹쳐 보이므로 덮이지 않음.
- 5단계: 추가 요청이 시간 초과로 실패하면 서버에는 들어갔을 수도 있음. "다시 시도"하면 같은 할 일이 두 개 생길 수 있음 → 재시도 전에 새로고침으로 확인하는 방법을 검토.
- 5단계: 실패한 추가("다시 시도" 대기 중)는 메모리에만 있어 앱을 끄면 사라짐.
- 6단계: 창 위치는 여전히 기억하지 않음. 설정을 파일로 옮길 때 localStorage 키 세 개도 함께 옮길지 정하기. 개발 빌드와 설치본은 주소가 달라 localStorage를 공유하지 않음.
- 6단계: 배율이 다른 모니터로 옮길 때 배경 도트 크기가 다시 맞는지 확인.
- 수정·삭제·순서 바꾸기·하위 할 일 추가는 MVP 이후 그대로.
