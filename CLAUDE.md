# TaskDock — Google Tasks 바탕화면 위젯

Tauri v2 (Rust) + SvelteKit(Svelte 5, 정적 SPA) + TypeScript. 대상: Windows 10/11.
지금은 개인용, **나중에 일반 공개 배포**가 목표다. 구조 결정은 배포 기준으로 한다.

## 세션 진행 규칙 (기능별로 세션을 나눠 진행 중)

1. 시작할 때 `docs/ROADMAP.md`를 읽고, 내가 맡은 단계와 "끝났다고 보는 기준"을 확인한다.
2. 이전 단계의 결정 사항은 `docs/DECISIONS.md`에 있다. 거기 적힌 결정을 뒤집어야 하면 사용자에게 먼저 묻는다.
3. 끝날 때: ROADMAP의 해당 단계 상태와 메모를 갱신하고, 새로 정한 것은 DECISIONS.md에 한 줄씩 추가한다.
   다음 세션이 이 문서들만 보고 이어갈 수 있어야 한다.
   `README.md`의 "주요 기능"·"로드맵" 표 상태(✅🔄⬜)도 같이 맞춘다. UI가 생기면 화면 캡처를 `docs/img/`에 넣고 README에 붙인다.
4. 맡은 단계 밖의 파일은 꼭 필요할 때만 건드린다.
5. git: 단계마다 `phase-<번호>-<이름>` 브랜치(예: `phase-1-desktop-pin`)에서 작업하고, 끝나면 PR로 `main`에 합친다.
   저장소는 **공개**(github.com/zizonpubao/taskdock)이므로 커밋 전에 `.env`·토큰·개인 경로가 섞이지 않았는지 확인한다.

## 원칙

- Google API 호출과 토큰은 **Rust 쪽에서만** 다룬다. 프런트에는 토큰을 절대 넘기지 않는다.
- 토큰은 Windows 자격 증명 관리자(`keyring`)에만 저장한다. 평문 파일·로그에 토큰 금지.
- 설정·로그는 AppData(Tauri `app_config_dir` / `app_log_dir`)에 저장한다. 실행 파일 폴더 금지.
- 앱 이름·UI 문구에 "Google"을 제품명처럼 쓰지 않는다 (OAuth 심사 반려 사유). "for Google Tasks" 정도는 가능.
- Rust의 Google 연동은 나중에 캘린더도 붙일 수 있게 공통 부분(OAuth·HTTP·토큰 갱신)과 API별 모듈을 나눈다.
- UI 문구는 한국어. 문자열은 나중에 다국어로 빼기 쉽게 한곳에 모아 둔다.

## 명령어

```powershell
npm install          # 프런트 의존성
npm run tauri dev    # 개발 실행
npm run tauri build  # 설치 파일 빌드 (NSIS)
npm run check        # Svelte/TS 타입 검사
cargo clippy --manifest-path src-tauri/Cargo.toml
```

## 참고

- 프로젝트 폴더 경로에 한글·`[]`·`◆`가 들어 있다. PowerShell에서는 `-LiteralPath`를 쓰고, 빌드 도구가 경로 때문에 실패하면 그걸 먼저 의심한다.
- 사용자 PC: Windows 11 build 26300 (24H2 이후 바탕화면 창 구조).
