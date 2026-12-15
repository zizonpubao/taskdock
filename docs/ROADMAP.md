# 로드맵

상태: ⬜ 시작 전 · 🔄 진행 중 · ✅ 완료. 각 단계는 별도 Claude 세션에서 진행한다.
단계가 끝나면 그 세션이 이 문서의 상태와 메모를 갱신한다.

| 단계 | 상태 | 내용 | 끝났다고 보는 기준 |
|---|---|---|---|
| 0. 준비 | 🔄 | 프로젝트 뼈대, 문서, git, 개발 환경, 구글 클라우드 설정 | `npm run tauri dev`로 창이 뜨고 `.env`가 준비됨 |
| 1. 바탕화면 고정 검증 | ⬜ | 투명·테두리 없는 창 + 바탕화면 고정 방식 비교 | 이 PC에서 Win+D 후에도 남아 있고, 입력창에 한글 입력이 됨 |
| 2. 인증 | ⬜ | 루프백 + PKCE 로그인, keyring 저장, 자동 갱신 | 로그인 후 재시작해도 로그인 상태 유지 |
| 3. Tasks API | ⬜ | Rust로 목록·할 일 조회, 추가, 완료/취소, 401이면 갱신 후 재시도 | 개발용 명령으로 실제 데이터 주고받기 |
| 4. UI | ⬜ | 캘린더 위젯과 어울리는 화면, 목록 선택, 추가·체크, 즉시 반영 + 실패 시 되돌리기 | 매일 쓸 만함 |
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
- 남은 일: 사용자가 Google Cloud 설정 후 `.env` 작성 (`docs/SETUP.md` 2번). 2단계 시작 전에 필요.

### 1. 바탕화면 고정 검증 — 출발점
설치된 캘린더 위젯(프로세스 `CalendarView`, WPF)을 조사한 결과 (2026-12-15):
- 최상위 창이며 **parent는 없고, owner가 바탕화면 아이콘 목록 창 `SysListView32`** (Progman 또는 WorkerW 아래 `SHELLDLL_DefView`의 자식).
- 확장 스타일 `0x08080180` = `WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_WINDOWEDGE`.
- 즉 **SetParent가 아니라 owner를 바탕화면으로 지정하는 방식**이고, 이 PC(build 26300)에서 Win+D에도 살아남는다.
- 그래서 시험 순서: ① owner 방식(`SetWindowLongPtr(GWLP_HWNDPARENT, SysListView32)`) → ② WorkerW/Progman에 SetParent (24H2 이후 구조와 이전 구조 모두) → ③ 맨 아래 z-order 유지 방식.
- 꼭 확인할 것: Win+D, 탐색기 재시작(explorer.exe가 다시 뜨면 owner가 사라짐 → `TaskbarCreated` 메시지로 다시 붙이기), 투명 배경 유지, 클릭·드래그·**한글 IME 입력**, 바탕화면 아이콘과 겹칠 때.
- `WS_EX_NOACTIVATE`를 쓰면 입력창에 포커스가 안 갈 수 있으니, 입력할 때만 해제하는 방식도 고려.
