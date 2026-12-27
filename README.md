<div align="center">

<img src="docs/img/logo.svg" width="120" alt="TaskDock 로고: 초록 바탕 위 체크 항목 두 줄이 있는 반투명 카드">

# 📌 TaskDock

### 할 일 목록을 Windows 바탕화면에 붙여 두는 위젯 · for Google Tasks

폰에서 적은 Google Tasks 할 일이 **PC 바탕화면 위에 그대로** 보입니다.
`Win + D`로 창을 다 내려도 위젯은 바탕화면에 남고, 체크·추가·수정은 그 자리에서 합니다.

![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-edition%202024-000000?logo=rust&logoColor=white)
![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078D4)
![Status](https://img.shields.io/badge/Status-지인%20시험%20중-F2A93B)
[![Site](https://img.shields.io/badge/Site-zizonpubao.github.io%2Ftaskdock-2F7A52)](https://zizonpubao.github.io/taskdock/)
![Built with Claude Code](https://img.shields.io/badge/Built%20with-Claude%20Code-D97757)

[![Windows용 내려받기](https://img.shields.io/badge/Windows용%20내려받기-v0.1.0%20테스트%20버전-1F6FEB?style=for-the-badge)](https://github.com/zizonpubao/taskdock/releases/download/v0.1.0/TaskDock_0.1.0_x64-setup.exe)

</div>

> 🚧 **지인 시험 중입니다.** 바탕화면 고정, 로그인, 할 일 조회·추가·완료, 위젯 화면, 자동 동기화, 창 위치 기억·트레이·자동 실행, 캘린더 위젯 옆에 자동으로 붙기, 할 일 수정·삭제까지 끝났고, 지인에게 설치 파일을 나눠 써 보는 중(8a단계)입니다.
> Google 앱 심사 전이라 로그인할 때 "확인되지 않은 앱" 경고가 나옵니다. 설치 방법은 [설치 안내](https://zizonpubao.github.io/taskdock/guide.html), 진행 상황은 아래 [로드맵](#-로드맵)에 있습니다.

<div align="center">

<img src="docs/img/widget.png" width="640" alt="TaskDock 위젯: 선착장 도트 그림 배경 위의 할 일 목록. 왼쪽은 할 일을 고치는 모습, 오른쪽은 배경을 고르는 메뉴">

<sub>예시 데이터로 찍은 개발 빌드 화면입니다. "개발 도구" 메뉴는 배포 빌드에 나오지 않습니다.</sub>

</div>

> ℹ️ TaskDock은 Google과 관계없는 개인 프로젝트이며, Google Tasks API를 사용합니다.
> 🌐 [홈페이지](https://zizonpubao.github.io/taskdock/) · [개인정보처리방침 / Privacy Policy](https://zizonpubao.github.io/taskdock/privacy.html) · [설치 안내](https://zizonpubao.github.io/taskdock/guide.html)

---

## 📥 설치

1. **[TaskDock_0.1.0_x64-setup.exe 내려받기](https://github.com/zizonpubao/taskdock/releases/download/v0.1.0/TaskDock_0.1.0_x64-setup.exe)** (3.7 MB, 관리자 권한 필요 없음)
2. 파일을 실행합니다. "Windows의 PC 보호" 창이 뜨면 **추가 정보 → 실행**을 누릅니다. 코드 서명을 하지 않아서 나오는 경고입니다.
3. 위젯에서 로그인합니다. "확인되지 않은 앱" 화면이 나오면 **고급 → TaskDock(으)로 이동**을 누릅니다. 아직 Google 심사 전이라 나오는 경고입니다.

자세한 순서와 지우는 방법은 [설치 안내](https://zizonpubao.github.io/taskdock/guide.html)에, 모든 버전과 SHA-256 값은 [Releases](https://github.com/zizonpubao/taskdock/releases)에 있습니다.

> 테스트 버전이며 Windows 11에서만 시험했습니다. 자동 업데이트가 없어서, 새 버전은 여기서 다시 받아 설치합니다.

## 📖 소개

할 일은 폰의 Google Tasks에 적는데, 정작 PC 앞에서는 브라우저 탭을 열어야 보입니다.
TaskDock은 그 목록을 **바탕화면 레이어**에 붙여 둡니다. 다른 창 위로 튀어나오지 않고, 바탕화면을 보면 늘 거기 있습니다.

- **설치형 데스크톱 앱**입니다. 브라우저가 아니라 Windows에서 실행 파일(`.exe`)로 돕니다
- 로그인·API 호출·토큰은 **Rust 쪽에서만** 다룹니다. 화면(웹뷰)에는 토큰이 넘어가지 않습니다
- 토큰은 **Windows 자격 증명 관리자**에만 저장합니다. 평문 파일·로그에 남기지 않습니다
- 서버 없음. PC와 Google 사이에서만 통신합니다
- 이미 쓰고 있는 캘린더 위젯 **오른쪽에 나란히** 붙습니다. 캘린더를 옮기면 따라가고, 메뉴에서 끌 수 있습니다

## 🧭 유스케이스

```mermaid
flowchart LR
    U(["🙋 사용자<br/>(PC)"])
    P(["📱 폰의 Google Tasks"])
    G(["☁️ Google Tasks API"])

    subgraph TaskDock["TaskDock (바탕화면 위젯)"]
        direction TB
        UC1(["로그인 · 로그아웃"])
        UC2(["목록 고르기"])
        UC3(["할 일 보기"])
        UC4(["할 일 추가 (마감일 선택)"])
        UC5(["완료 체크 · 취소"])
        UC6(["새로고침 · 자동 동기화"])
        UC7(["할 일 수정 · 삭제"])
    end

    U --> UC1
    U --> UC2
    U --> UC3
    U --> UC4
    U --> UC5
    U --> UC7
    UC1 --> G
    UC3 --> G
    UC4 --> G
    UC5 --> G
    UC6 --> G
    UC7 --> G
    P -.-|같은 계정| G
```

## ✨ 주요 기능

| # | 기능 | 상태 | 요약 |
|---|---|---|---|
| 1 | 바탕화면 고정 | ✅ | 투명·테두리 없는 창을 바탕화면 레이어에 고정. `Win + D`, 탐색기 재시작 후에도 유지 |
| 2 | 한글 입력 | ✅ | 평소엔 클릭해도 앞으로 안 튀어나오고, 입력창을 누를 때만 포커스를 받아 한글 IME 입력 |
| 3 | 로그인 | ✅ | 시스템 브라우저로 로그인(루프백 + PKCE), 재시작해도 로그인 유지, 토큰 자동 갱신 |
| 4 | 할 일 조회 · 추가 · 완료 | ✅ | 목록 선택, 추가(마감일은 날짜만), 체크 · 체크 취소 |
| 5 | 위젯 화면 | ✅ | 캘린더 위젯과 어울리는 반투명 카드, 완료 항목은 접어서 표시, 즉시 반영 + 실패 시 되돌리기, 도트 배경 고르기 |
| 6 | 동기화 | ✅ | 폰에서 바꾼 내용이 2분 안팎에 저절로 반영, 절전 해제 · 네트워크 재연결 시 새로고침, 오프라인이면 조용히 기다렸다 복구 |
| 7 | 창 · 트레이 | ✅ | 자리 · 높이 기억(모니터가 바뀌면 보이는 곳으로), 항상 위, 트레이 메뉴, Windows 시작 시 자동 실행, 중복 실행 방지 |
| 8 | 캘린더 도킹 | ✅ | 캘린더 위젯 창 오른쪽에 자동으로 붙고 따라 움직임 (켜고 끄기). 캘린더가 없으면 일반 위젯처럼 동작 |
| 9 | 할 일 수정 · 삭제 | ✅ | 제목을 누르면 그 자리에서 제목 · 메모 · 마감일 수정. 지운 뒤 6초 동안 되돌리기, 하위 할 일은 함께 삭제 |
| 10 | 설치 파일 · 사이트 | ✅ | 관리자 권한 없이 설치하는 NSIS 설치 파일, [홈페이지 · 개인정보처리방침 · 설치 안내](https://zizonpubao.github.io/taskdock/), [내려받기 (테스트 버전)](https://github.com/zizonpubao/taskdock/releases) (지인 시험 중) |

### ✏️ 고치고 지우기

할 일 **제목을 누르면** 그 자리에서 제목 · 메모 · 마감일을 고칠 수 있습니다. **저장**이나 Enter로 저장하고 Esc로 닫습니다.

- 고친 항목만 보내므로, 그사이 폰에서 바꾼 다른 내용은 덮어쓰지 않습니다
- 저장하지 못하면 화면을 되돌리고 적은 글은 남겨 둡니다. "다시 시도"를 누르면 이어서 저장합니다
- **삭제**를 누르면 바로 사라지고 6초 동안 **되돌리기**가 보입니다. 하위 할 일이 있으면 함께 지워지고 개수를 알려 줍니다
- Google 문서나 채팅에서 **배정된 할 일**도 보입니다. 지우면 그쪽의 할 일까지 지워지므로 먼저 경고하고, 한 번 더 눌러야 지웁니다

### 🎨 배경 고르기

위젯 오른쪽 위 **⋯** 메뉴에서 도트 그림 네 장과 "그림 없음" 중에 고릅니다. 체크박스와 작은 글자 색도 그림에 맞춰 바뀝니다.

<div align="center">
<img src="docs/img/backdrops.png" width="900" alt="배경 네 가지: 숲 호수 선착장, 눈 덮인 산장, 노을 등대, 밤 도시 옥상">
</div>

그림은 [pixelcore](https://github.com/xikhar/pixelcore)(MIT)로 미리 그려 둔 PNG입니다. 앱에는 그리는 엔진이 들어가지 않아서 움직이는 배경처럼 GPU를 계속 쓰지 않습니다. 원본은 [art/backdrops](art/backdrops/README.md)에 있습니다.

### 🗂 자리와 트레이

- 위젯은 풍경이나 머리글을 잡고 끌어 옮기고, 카드 **아래쪽 가장자리**를 끌면 높이가 바뀝니다. 다음에 켜도 그 자리, 그 높이로 뜹니다
- 놓아 둔 모니터가 없어지면 주 모니터의 보이는 곳으로 옮겼다가, 다시 연결하면 원래 자리로 돌아갑니다
- 작업 표시줄 오른쪽의 TaskDock 아이콘을 **왼쪽 클릭**하면 위젯이 잠깐 다른 창 앞으로 나오고, **오른쪽 클릭**하면 메뉴(숨기기 · 항상 위 · 캘린더 옆에 붙이기 · 자동 실행 · 로그 폴더 열기 · 종료)가 나옵니다

### 🧲 캘린더 옆에 붙이기

설치된 캘린더 위젯(`CalendarView`)이 바탕화면에 있으면 그 오른쪽에 붙고, 높이도 캘린더에 맞춥니다.

| 상황 | 동작 |
|---|---|
| 캘린더를 옮기거나 크기를 바꿈 | 바로 따라감 |
| 오른쪽에 자리가 모자람 | 왼쪽에 붙음. 왼쪽도 모자라면 원래 자리 |
| 캘린더가 없거나 꺼지거나 숨겨짐 | 있던 자리에 그대로 있음. 다시 나타나면 다시 붙음 |
| 붙어 있는 TaskDock을 끌어 옮김 | 조금 움직이면 되돌아가고, 멀리 놓으면 떨어짐. 캘린더 옆에 다시 가까이 놓으면 붙음 |

다른 프로그램의 창이므로 위치만 읽고 건드리지 않습니다. 캘린더가 가만히 있으면 하는 일이 거의 없습니다.

### 📝 로그

문제가 생겼을 때 원인을 볼 수 있게 `%LOCALAPPDATA%\com.taskdock.widget\logs`에 로그를 남깁니다(최대 약 1 MB, 이 PC에만).
토큰과 할 일 내용은 적지 않습니다. 트레이 메뉴의 **로그 폴더 열기**로 볼 수 있고, 읽는 법은 [docs/ROADMAP.md](docs/ROADMAP.md)의 7단계에 있습니다.

### 📌 바탕화면에 붙는 방식

설치된 다른 바탕화면 위젯을 분석해서, 창을 바탕화면의 **자식**으로 넣는 대신 바탕화면 아이콘 목록 창(`SysListView32`)을
**owner**로 지정하는 방식을 골랐습니다. 이 PC(Windows 11 24H2 이후)에서 세 방식을 직접 비교한 결과입니다.

| 확인 항목 | ① owner (채택) | ② 바탕화면 자식 | ③ 맨 아래 z-order |
|---|---|---|---|
| `Win + D` 후 남음 | ✅ | ✅ | ❌ |
| 한글 IME 입력 | ✅ | ✅ | — |
| 탐색기 재시작 | ✅ 자동 재연결 | ❌ 창이 함께 파괴됨 | — |

①이 실패하는 환경에서는 ② → ③ 순서로 대체합니다. 탐색기가 다시 뜨면 `TaskbarCreated` 메시지와 1초 주기 감시로 새 바탕화면 창에 다시 붙습니다.

### 🔐 로그인 한 번의 시퀀스

```mermaid
sequenceDiagram
    actor U as 사용자
    participant W as 위젯 화면 (Svelte)
    participant R as Rust (google::auth)
    participant B as 시스템 브라우저
    participant G as Google OAuth
    participant K as 자격 증명 관리자

    U->>W: 로그인 클릭
    W->>R: invoke("auth_login")
    R->>R: PKCE verifier · state 생성, 127.0.0.1 임의 포트에서 대기
    R->>B: 동의 화면 열기
    B->>G: 로그인 · Tasks 권한 동의
    G-->>R: 127.0.0.1로 리디렉션 (code, state)
    R->>G: code + verifier로 토큰 교환
    G-->>R: access token · refresh token
    R->>K: refresh token 저장 (access token은 메모리만)
    R-->>W: auth-status 이벤트 { state: signed_in }
    W-->>U: "로그인됨"
```

## 🛠 기술 스택

| 구분 | 기술 | 비고 |
|---|---|---|
| 앱 셸 | Tauri v2 | WebView2 기반, 실행 파일이 작고 상시 실행에 가벼움 |
| 화면 | SvelteKit (정적 SPA) · Svelte 5 · TypeScript | UI 문구는 `src/lib/strings.ts` 한곳에 모음 (다국어 대비) |
| 네이티브 | Rust · `windows` 크레이트 (Win32) | 바탕화면 고정, 창 스타일 서브클래스, 탐색기 재시작 감지 |
| 인증 | OAuth 2.0 루프백 + PKCE (S256) | `reqwest` · `sha2` · `tokio` |
| 토큰 저장 | Windows 자격 증명 관리자 | `keyring-core` + `windows-native-keyring-store` |
| 데이터 | Google Tasks API v1 | 401이면 토큰 갱신 후 1회 재시도 |
| 배경 그림 | pixelcore로 미리 그린 240×480 도트 PNG | 엔진은 앱에 넣지 않음 |
| 배포 | NSIS 설치 파일(현재 사용자 설치, WebView2 부트스트래퍼 포함) · 사이트는 GitHub Pages | 자동 업데이트 · 코드 서명은 8단계 |
| 개발 도구 | Claude Code | 단계별 세션 · 브랜치 · PR로 진행 |

## 🏗 아키텍처

**Google API와 토큰은 Rust 안에만** 있습니다. 화면은 명령을 부르고 결과(상태 · 목록)만 받습니다.

```mermaid
flowchart TD
    UI["src/ 위젯 화면<br/>(SvelteKit · Svelte 5)"] -->|"invoke(명령)"| CMD["src-tauri/src/lib.rs<br/>명령 등록"]
    CMD --> WID["widget.rs · tray.rs<br/>자리 · 항상 위 · 트레이 · 자동 실행"]
    WID --> DESK["desktop/<br/>바탕화면 고정 · z-order · 입력 모드 · 캘린더 따라가기"]
    WID --> SET[("settings.json<br/>(AppData)")]
    CMD --> GOO["google/<br/>공통: config · auth · loopback · http · store"]
    GOO --> TASKS["google/tasks.rs<br/>Tasks API"]
    GOO -.->|"나중에"| CAL["google/calendar.rs"]
    DESK -->|"Win32"| SHELL[("Windows 바탕화면<br/>Progman · WorkerW · SysListView32")]
    DESK -.->|"위치만 읽음"| CALW[("캘린더 위젯 창<br/>CalendarView")]
    GOO -->|"refresh token"| KEY[("자격 증명 관리자")]
    TASKS -->|"HTTPS"| API[("Google Tasks API")]
    CMD -->|"auth-status · desktop-status · power · widget-state 이벤트"| UI
```

## 📁 프로젝트 구조

```
taskdock/
├── src/                      # 위젯 화면 (SvelteKit, 정적 SPA)
│   ├── lib/components/       # 머리글 · 추가 폼 · 할 일 줄 · 편집 칸 · 배경 · 로그인 · 개발 도구
│   ├── lib/tasks.svelte.ts   # 할 일 상태 (즉시 반영 · 되돌리기)
│   ├── lib/sync.ts           # 자동 새로고침 일정 (주기 · 절전 해제 · 재연결)
│   ├── lib/backdrops.svelte.ts # 배경 목록과 고른 배경
│   ├── lib/api.svelte.ts     # Rust 명령 호출
│   ├── hooks.client.ts       # 화면 오류를 로그로
│   ├── lib/strings.ts        # UI 문구 모음
│   └── routes/+page.svelte   # 위젯 조립
├── art/backdrops/            # 배경 그림 원본
├── src-tauri/
│   ├── src/
│   │   ├── desktop/          # 바탕화면 고정 (owner · parent · bottom), 탐색기 재시작 감시, 캘린더 창 찾기
│   │   ├── google/           # OAuth · 토큰 갱신 · 자격 증명 저장 · Tasks API
│   │   ├── widget.rs         # 보이기 · 항상 위 · 자리 · 캘린더 옆에 붙기 · 자동 실행
│   │   ├── placement.rs      # 자리 계산 (모니터 · 배율 · 캘린더 옆)
│   │   ├── settings.rs       # 설정 파일
│   │   ├── logfile.rs        # 로그 파일 (크기 제한 · 남겨도 되는 것만)
│   │   ├── tray.rs           # 트레이 아이콘과 메뉴
│   │   ├── power.rs          # 화면 켜짐 · 절전 해제 알림
│   │   ├── strings.rs        # Rust 쪽 문구 (트레이 메뉴 · 로그인 완료 페이지)
│   │   └── lib.rs            # 앱 시작 · 명령 등록
│   ├── build.rs              # .env의 OAuth 클라이언트 값을 빌드 때 포함
│   ├── nsis/hooks.nsh        # 제거할 때 로그인 정보도 지우기 ("애플리케이션 데이터 삭제하기" 체크 시)
│   └── tauri.conf.json
├── docs/
│   ├── SETUP.md              # 개발 환경 · Google Cloud 설정
│   ├── ROADMAP.md            # 단계별 진행 상황과 메모
│   └── DECISIONS.md          # 결정 사항과 이유
├── site/                     # 홈페이지 · 개인정보처리방침 · 설치 안내 (GitHub Pages)
├── .github/workflows/pages.yml # main에 푸시되면 site/를 Pages에 배포
└── .env.example              # GOOGLE_CLIENT_ID / GOOGLE_CLIENT_SECRET
```

## 🚀 로컬 실행

Windows 10/11 기준입니다. 처음이면 [docs/SETUP.md](docs/SETUP.md)를 따라 Rust · MSVC 빌드 도구를 설치하고,
Google Cloud에서 OAuth 클라이언트(데스크톱 앱)를 만들어 `.env`에 넣습니다.

```powershell
npm install
npm run tauri dev
```

화면만 볼 때는 `npm run dev` 후 브라우저로 `http://localhost:1420`을 열면 로그인 없이 예시 데이터로 뜹니다 (개발 빌드만).

첫 실행은 Rust 의존성 컴파일 때문에 몇 분 걸립니다. `.env`가 없어도 빌드는 되고, 로그인 기능만 꺼집니다.

```powershell
npm run check                                          # Svelte · TS 타입 검사
cargo clippy --manifest-path src-tauri/Cargo.toml      # Rust 린트
cargo test --manifest-path src-tauri/Cargo.toml --lib  # 단위 테스트
npm run tauri build                                    # 설치 파일 (NSIS) → src-tauri/target/release/bundle/nsis/
```

> 💡 개발 중에는 환경 변수 `TASKDOCK_PIN=owner|parent|bottom`으로 바탕화면 고정 방식을 골라 비교할 수 있습니다.

## 🗺 로드맵

단계마다 별도 세션 · 브랜치(`phase-<번호>-<이름>`)에서 작업하고 PR로 합칩니다. 자세한 메모는 [docs/ROADMAP.md](docs/ROADMAP.md)에 있습니다.

| 단계 | 내용 | 상태 |
|---|---|---|
| 0. 준비 | 프로젝트 뼈대, 문서, 개발 환경, Google Cloud 설정 | ✅ |
| 1. 바탕화면 고정 | 투명 창 + 고정 방식 비교, `Win + D` · 한글 입력 · 탐색기 재시작 | ✅ |
| 2. 인증 | 루프백 + PKCE 로그인, 자격 증명 관리자 저장, 자동 갱신 | ✅ |
| 3. Tasks API | 목록 · 할 일 조회, 추가, 완료/취소 | ✅ |
| 4. UI | 캘린더 위젯과 어울리는 화면, 즉시 반영 + 실패 시 되돌리기, 배경 고르기 | ✅ |
| 5. 동기화 | 주기 동기화, 절전 해제 · 재연결 시 새로고침 | ✅ |
| 6. 창 · 트레이 | 자리 · 높이 기억, 항상 위, 트레이, 자동 실행, 중복 실행 방지 | ✅ |
| 6b. 캘린더 도킹 | 캘린더 위젯 오른쪽에 자동으로 붙기 (켜고 끄기) | ✅ |
| 7. 직접 써 보기 | 로그 파일, 1~2주 사용, 불편 사항 정리 | 🔄 |
| 7b. 할 일 수정 · 삭제 | 제목 · 메모 · 마감일 고치기, 지우기와 되돌리기 | ✅ |
| 8a. 지인 배포 | OAuth 앱 프로덕션 전환, 홈페이지 · 개인정보처리방침, 친구용 설치 파일과 안내문 | ✅ |
| 8. 배포 준비 | 자동 업데이트, 코드 서명, Win10 테스트, OAuth 심사 | ⬜ |

배포는 단계적으로 합니다: 본인 사용 → 지인(100명 이하, 심사 전) → 일반 공개(Google OAuth 심사 후).

## 👤 Author

**zizonpubao** · Built with [Claude Code](https://claude.com/claude-code)

문의 · 버그 제보: [GitHub Issues](https://github.com/zizonpubao/taskdock/issues)

## 📄 라이선스

공개 배포 전에 정합니다. 그전까지는 열람용으로만 공개합니다.
