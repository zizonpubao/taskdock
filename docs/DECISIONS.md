# 결정 사항

한 줄에 하나씩. 날짜 · 결정 · 이유. 뒤집을 때는 지우지 말고 새 줄로 "~를 대체" 라고 적는다.

- 2026-12-15 · Tauri v2 + SvelteKit(정적 SPA, Svelte 5) + TS · 상시 실행에 가볍고, 상태 관리가 늘어날 걸 대비해 Vanilla 대신 Svelte.
- 2026-12-15 · 앱 이름 `TaskDock`, identifier `com.taskdock.widget` (가칭) · "Google"이 들어간 이름은 OAuth 심사에서 반려됨. **identifier는 공개 배포 전에 확정**해야 함 (바꾸면 설정 경로·keyring 항목·자동 실행 등록이 어긋남. 그 전까지는 사용자 PC 한 대만 영향).
- 2026-12-15 · 설치된 캘린더 위젯(`CalendarView`) 오른쪽에 나란히 두는 게 기본 사용 형태 · 사용자 요청. 디자인은 그 위젯(초록 배경, 둥근 반투명 카드)과 어울리게 하되 더 나은 방향이면 바꿔도 됨.
- 2026-12-15 · 캘린더 자동 도킹은 MVP 이후(6b단계)에 켜고 끌 수 있는 옵션으로 · 다른 프로그램 창이라 그 앱이 업데이트되면 깨질 수 있으므로 없어도 동작해야 함.
- 2026-12-15 · 나중에 캘린더 위젯도 직접 만들어 대체할 예정 · Rust의 Google 연동은 공통(OAuth·HTTP·토큰)과 API별 모듈로 분리. 캘린더 권한 추가 시 재동의와 심사 범위 확대가 필요함을 염두.
- 2026-12-15 · 캘린더의 `[할일]` 일정은 Tasks로 옮기지 않음 · 사용자 답변. 가져오기 기능 불필요.
- 2026-12-15 · 배포는 단계적으로: 본인 사용 → (심사 없이 100명 이하) → 일반 공개(OAuth 심사) · Tasks 권한은 "민감한" 범위라 공개하려면 심사(개인정보처리방침, 소유 도메인, 시연 영상) 필요. 보안 평가(CASA)는 불필요.
- 2026-12-15 · MVP 기본값: 추가 시 마감일 지정 가능(날짜만, Tasks API가 시간을 저장하지 않음), 완료 항목은 접어서 표시, 수정·삭제는 MVP 이후.
- 2026-12-15 · client_secret은 빌드할 때 실행 파일에 포함 · 구글은 설치형 앱의 secret을 비밀로 보지 않음. `.env`는 git에 올리지 않고 `.env.example`만 올림.
- 2026-12-15 · 바탕화면 고정은 ① owner 방식(`GWLP_HWNDPARENT` = 바탕화면 `SysListView32`)을 기본으로, 실패하면 ② Progman/WorkerW 자식 → ③ 맨 아래 z-order 순으로 대체 · 이 PC에서 ①만 Win+D·한글 입력·탐색기 재시작을 모두 통과. ②는 탐색기 재시작 때 창이 파괴되고, ③은 Win+D에 가려짐.
- 2026-12-15 · 위젯 창은 평소 `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, 입력창을 누를 때만 NOACTIVATE를 빼고 포커스가 빠지면 되돌림 · 클릭해도 다른 창 위로 튀어나오지 않으면서 한글 IME 입력이 됨.
- 2026-12-15 · 탐색기 재시작 대응은 `TaskbarCreated` 메시지와 1초 주기 바탕화면 창 비교를 함께 씀 · 재시작 직후엔 바탕화면 창이 늦게 생길 수 있고, 24H2 이전에는 Win+D 때 DefView가 다른 창으로 옮겨 가므로 메시지만으로는 부족.
- 2026-12-15 · 개발 중 고정 방식은 환경 변수 `TASKDOCK_PIN`(owner/parent/bottom)으로 고를 수 있음 · 다른 PC·Windows 버전에서 비교 시험하기 위해. 사용자 설정으로 노출할지는 7단계 이후 판단.
- 2026-12-15 · OAuth는 루프백(`http://127.0.0.1:<임의 포트>/`) + PKCE(S256), `access_type=offline` + `prompt=consent` · 설치형 앱의 표준 방식. consent를 매번 받아야 재로그인 때도 refresh token이 다시 온다.
- 2026-12-15 · 권한은 Tasks(`auth/tasks`)만 요청. 계정 이메일 표시는 하지 않음 · `openid email`을 더하면 동의 항목이 늘어남. 계정 표시가 필요해지면 그때 추가를 검토(심사 범위에는 영향 적음).
- 2026-12-15 · refresh token은 자격 증명 관리자 일반 자격 증명 `com.taskdock.widget/google`(persistence Local)에 `{refresh_token, scope}` JSON으로 저장. access token은 메모리에만 · 평문 파일 금지 원칙. scope를 함께 두어 나중에 캘린더 권한 추가 시 재동의 필요 여부를 판단.
- 2026-12-15 · `keyring` 대신 `keyring-core` + `windows-native-keyring-store` 크레이트 사용 · keyring 4.x는 앱이 저장소를 직접 고르는 경우 keyring-core를 쓰라고 안내함. Windows 저장소만 링크.
- 2026-12-15 · 토큰 갱신 실패 처리: `invalid_grant`(권한 취소·만료)일 때만 저장된 토큰을 지우고 로그아웃. 네트워크 오류는 로그인 유지 · 오프라인에서 켰다고 로그아웃되면 안 됨.
- 2026-12-15 · 동의 화면에서 Tasks 권한 체크를 해제하면 받은 토큰을 바로 취소(revoke)하고 로그인 실패(`scope_denied`)로 처리 · 세분화된 동의(granular consent) 대응.
- 2026-12-15 · HTTP는 `reqwest` + native-tls(Windows schannel) · 기본 rustls(aws-lc-rs)는 빌드 도구가 더 필요하고, schannel은 Windows 인증서 저장소·회사 프록시 인증서를 그대로 씀.
- 2026-12-15 · OAuth 클라이언트 값은 `src-tauri/build.rs`가 환경 변수 또는 `.env`(저장소 루트 → 위로 본 프로젝트 폴더까지)에서 읽어 `TASKDOCK_GOOGLE_CLIENT_*`로 컴파일 시 포함. 값이 없으면 로그인만 꺼진 채로 빌드됨 · 다른 사람이 클론해도 빌드는 되게. worktree에서도 원래 폴더의 `.env`를 씀.
- 2026-12-15 · Google 연동 Rust 구조: `src-tauri/src/google/`{`config`,`auth`,`loopback`,`store`,`http`,`error`} 공통 + API별 `tasks`(나중에 `calendar`). API 모듈은 `http::Api`(토큰 자동 부착, 401이면 토큰 버리고 갱신 후 1회 재시도)만 씀 · 캘린더 확장 대비.
- 2026-12-15 · Rust 쪽 사용자 문구(브라우저 로그인 완료 페이지 등)는 `src-tauri/src/strings.rs`에 모음 · 프런트 `src/lib/strings.ts`와 함께 다국어화 대상.
- 2026-12-15 · Tasks 데이터의 날짜 형식: 마감일 `due`는 프런트와 `"YYYY-MM-DD"` 문자열로 주고받음(API의 RFC3339에서 날짜 부분만 그대로 자르고, 보낼 때는 `YYYY-MM-DDT00:00:00.000Z`). 시간대 변환은 하지 않음. 완료 시각 `completed_at`·수정 시각 `updated`는 API의 RFC3339(UTC) 문자열 그대로 · Tasks API가 마감일의 시간을 저장하지 않고 날짜만 의미가 있어서, 로컬 시간대로 바꾸면 한국(UTC+9)에서는 맞지만 UTC보다 서쪽 지역에서 하루 밀린다. 실제 시각은 표시할 때 프런트에서 로컬로 바꾸면 됨.
- 2026-12-15 · 프런트로 넘기는 할 일 타입은 `Task {id, title, notes, due, completed, completed_at, parent, position, updated, hidden, deleted}`, 목록은 `TaskList {id, title, updated}`(Rust `google::tasks`, 필드 이름 snake_case). 할 일은 Rust에서 상위(position 순) → 그 하위(position 순)로 정렬해 보냄 · API 응답 순서가 화면 순서를 보장하지 않음. 상위가 결과에 없는 하위는 최상위로 취급.
- 2026-12-15 · 할 일 조회(`tasks_list`) 기본값은 완료·숨김 포함, 삭제 제외. 완료 항목을 볼 때는 숨김도 함께 켬 · 폰/웹 앱에서 완료한 항목은 `hidden`인 경우가 많아 `showHidden` 없이는 완료 항목이 빠짐. `showDeleted`·`updatedMin`은 5단계 동기화용으로 인자만 열어 둠.
- 2026-12-15 · 새 할 일은 목록 맨 위·최상위에 추가(`parent`/`previous` 없이 insert). 완료 취소는 `{status: "needsAction", completed: null}` PATCH · Google Tasks 앱의 기본 동작과 같음. `completed`를 null로 지우지 않으면 완료 시각이 남음.
- 2026-12-15 · 요청 전에 거를 수 있는 입력 오류(빈 제목, 잘못된 날짜)는 `GoogleError::InvalidInput`(code `invalid_input`, detail은 항목 이름 `title`/`due`)으로 돌려줌 · 프런트가 항목별 문구를 고를 수 있게. 문구 자체는 `strings.ts`에.
- 2026-12-15 · Tasks 명령 이름은 `tasks_lists`·`tasks_list`·`tasks_add`·`tasks_set_completed`(인자는 camelCase: `listId`, `taskId`, `showCompleted`…) · 3단계 검증용이지만 4단계 UI에서도 그대로 쓰는 정식 명령. 페이지 넘김(`nextPageToken`)은 Rust에서 끝까지 넘겨 한 번에 돌려줌(상한 100페이지).
- 2026-12-16 · 4단계 화면 디자인은 **pixelcore**를 활용 · 사용자 요청. pixelcore가 정확히 무엇인지(라이브러리·디자인 시스템·도구 등)와 어디서 가져오는지는 3단계 세션에서 확인하지 못함 → 4단계 시작 때 사용자에게 먼저 확인.
- 2026-12-16 · pixelcore는 github.com/xikhar/pixelcore(MIT, Claude용 픽셀 아트 스킬 + WebGL2 엔진)로 사용자가 확인. 위젯에는 **미리 그린 정지 PNG만** 넣고 엔진은 넣지 않음 · 사용자 선택. 하루 종일 떠 있는 위젯이라 GPU·배터리를 쓰지 않게. 글자는 일반 한글 글꼴.
- 2026-12-16 · 배경은 여러 장 중에서 고를 수 있게 함 · 사용자 요청.
