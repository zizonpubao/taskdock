# 처음 설정 (사용자가 직접 할 일)

## 1. 개발 환경 (한 번만)

PowerShell에서 하나씩 실행하세요. 둘 다 관리자 권한 확인 창(UAC)이 뜰 수 있어요.

**MSVC C++ 빌드 도구** (몇 GB, 10~20분):

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

**Rust**:

```powershell
winget install --id Rustlang.Rustup
```

설치 후 **새 터미널**을 열고 확인:

```powershell
rustup default stable-msvc
```

```powershell
cargo --version
```

WebView2는 이미 설치돼 있습니다(Windows 11 기본). Node는 v26이 설치돼 있습니다.

## 2. Google Cloud 설정

https://console.cloud.google.com 에서 진행합니다. 메뉴 이름은 콘솔 개편에 따라 조금 다를 수 있어요.

1. **프로젝트 만들기**: 상단 프로젝트 선택 → 새 프로젝트 → 이름 예: `TaskDock`.
2. **Tasks API 사용 설정**: API 및 서비스 → 라이브러리 → "Google Tasks API" 검색 → 사용.
3. **OAuth 동의 화면** (Google 인증 플랫폼):
   - 브랜딩: 앱 이름 `TaskDock` (**"Google"이 들어간 이름 금지**), 사용자 지원 이메일, 개발자 연락처.
   - 대상(Audience): **외부(External)**.
   - 데이터 액세스: 범위 추가 → `https://www.googleapis.com/auth/tasks`.
   - 대상 화면에서 **앱 게시 → "프로덕션"으로 전환**. 테스트 상태로 두면 7일마다 다시 로그인해야 해요.
     심사는 아직 안 받아도 되고, 로그인할 때 "확인되지 않은 앱" 경고만 뜹니다 (고급 → 이동).
4. **OAuth 클라이언트 만들기**: 클라이언트 → 클라이언트 만들기 → 유형 **데스크톱 앱** → 이름 `TaskDock Desktop`.
5. 발급된 값을 프로젝트 폴더의 `.env`에 저장 (`.env.example`을 복사해서):

   ```
   GOOGLE_CLIENT_ID=xxxx.apps.googleusercontent.com
   GOOGLE_CLIENT_SECRET=GOCSPX-xxxx
   ```

   `.env`는 git에 올라가지 않아요. 채팅에 secret 값을 붙여 넣을 필요는 없고, 파일에만 저장하면 됩니다.
   값은 **빌드할 때** 실행 파일에 들어갑니다(`src-tauri/build.rs`). `.env`를 고친 뒤에는 `npm run tauri dev`를 다시 실행하세요.
   git worktree(`.claude/worktrees/...`)에서 빌드해도 원래 프로젝트 폴더의 `.env`를 찾아 씁니다.
   환경 변수 `GOOGLE_CLIENT_ID`/`GOOGLE_CLIENT_SECRET`이 있으면 그 값이 우선합니다.

## 3. 확인

```powershell
npm run tauri dev
```

첫 빌드는 Rust 의존성 컴파일 때문에 몇 분 걸립니다. 창이 뜨면 0단계 완료.
