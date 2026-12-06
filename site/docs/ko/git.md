---
title: Washi에서 Git으로 노트 동기화: 데스크톱과 모바일
description: Washi에서 Git 설정하기: Mac, Windows, Linux의 사이드바에서 커밋, 풀, 푸시, 동기화하고, iPhone, iPad, Android에서는 HTTPS나 SSH로 동기화합니다.
nav: Git과 동기화
h1: Git과 동기화
lead: 노트를 Git 저장소에 보관하면 모든 컴퓨터와 휴대폰에 같은 노트가 나타나고, 전체 기록도 남습니다.
---

Washi에는 자체 클라우드가 없습니다. 어디서나 같은 노트를 쓰려면 Git 저장소에 보관하세요. 예를 들어 GitHub, GitLab 또는 내 서버의 비공개 저장소를 쓸 수 있습니다. iPhone과 iPad에서는 iCloud Drive를 쓰는 방법도 있습니다.

## 컴퓨터에서 {#on-the-computer}

### 필요한 것 {#what-you-need}

Washi는 컴퓨터에 설치된 `git` 명령을 실행하므로, 내 Git 설정, SSH 키, 저장된 비밀번호가 그대로 적용됩니다.

| 시스템 | Git 설치 |
|---|---|
| macOS | 터미널에서 `xcode-select --install` 또는 `brew install git`을 실행합니다 |
| Windows | [Git for Windows](https://git-scm.com/download/win)를 설치합니다 |
| Linux | `sudo apt install git`, `sudo dnf install git` 또는 배포판의 패키지 |

### 저장소 준비하기 {#set-up-a-repository}

노트가 이미 저장소에 있다면 3단계로 건너뛰세요.

1. 빈 비공개 저장소를 만듭니다. 예를 들어 GitHub에서 **New repository**를 누르고, 이름을 `notes`로 정하고, **Private**을 고릅니다.
2. 터미널에서 복제합니다.
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Washi에서 파일 → 폴더 열기(<kbd>cmd-shift-o</kbd>)를 고르고 그 폴더를 선택합니다.

이제 사이드바 **파일** 탭 아래쪽에 Git 패널이 나타납니다. 브랜치, 변경된 파일 수, 커밋 메시지 입력란, 버튼 네 개가 있습니다.

아직 저장소에 없는 노트는 그 폴더에서 `git init`을 실행한 다음 `git remote add origin <address>`를 실행하면 저장소로 만들 수 있습니다.

### Git 패널 {#the-git-panel}

| 버튼 | 하는 일 | 같은 명령 |
|---|---|---|
| 커밋 | 폴더의 모든 변경 사항을 기록에 저장합니다. | `git add -A`와 `git commit` |
| 풀 | 서버의 커밋을 가져오며, 커밋하지 않은 변경 사항은 유지합니다. | `git pull --rebase --autostash` |
| 푸시 | 내 커밋을 서버로 보냅니다. | `git push` |
| 동기화 | 커밋, 풀, 푸시를 차례로 실행하고, 문제가 생기면 그 자리에서 멈춥니다. | 세 가지 모두 |

- **커밋 메시지**는 선택 사항입니다. 비워 두면 Washi가 “Update notes: Plan.md and Ideas.md”처럼 파일 이름으로 메시지를 만듭니다.
- 메시지 입력란에서 <kbd>enter</kbd>를 누르면 커밋됩니다.
- **원격이 없으면** 동기화는 커밋만 합니다.
- **한 번도 푸시하지 않은 브랜치**는 `git push -u origin <branch>`처럼 `origin`(또는 유일한 원격)으로 보내지고, 그 원격을 추적하도록 설정됩니다.

대부분은 **동기화** 버튼 하나면 충분합니다. 글을 쓰고 동기화를 누르면, 다른 컴퓨터는 다음 동기화 때 노트를 받습니다.

### 사이드바의 파일 문자 {#file-letters-in-the-sidebar}

| 문자 | 뜻 |
|---|---|
| M | 마지막 커밋 이후 수정됨 |
| A | 다음 커밋에 추가됨 |
| U | 새 파일, 아직 Git에 없음 |
| R | 이름이 바뀜 |
| D | 삭제됨 |
| ! | 충돌 |

안에 변경 사항이 있는 폴더에도 표시가 붙습니다.

### 충돌 {#conflicts}

두 컴퓨터에서 같은 줄을 바꾸면 풀이나 동기화가 멈추고, 예를 들어 “리베이스 중단됨: 1개 파일에 충돌이 있습니다. 충돌을 해결한 다음 계속을 누르십시오.”라고 알려 줍니다. 충돌이 난 파일에는 `!`가 표시됩니다.

1. 표시된 노트를 하나씩 엽니다. Git이 두 버전을 표시 줄 사이에 모두 넣어 두었습니다.
  ```text
  <<<<<<< HEAD
  서버의 텍스트
  =======
  내 텍스트
  >>>>>>> Your commit
  ```
2. 남길 내용으로 노트를 고치고, 표시 줄을 지운 다음 저장합니다.
3. **계속**을 누릅니다.

**중단**을 누르면 포기하고 모든 것을 풀 이전 상태로 되돌립니다.

### 로그인 {#signing-in}

Washi에 “Git이 원격에 로그인할 수 없습니다.”라는 메시지가 나오면, 이 컴퓨터의 Git이 아직 저장소에 접근할 수 없는 상태입니다. 터미널에서 한 번만 설정하면 Washi도 그 로그인을 그대로 씁니다. 다음 중 어느 방법이든 됩니다.

- **GitHub CLI:** `gh auth login`을 실행한 다음 `gh auth setup-git`을 실행합니다.
- **SSH:** `ssh-keygen -t ed25519`로 키를 만들고, 공개 키를 계정에 추가한 뒤(GitHub에서는 Settings → SSH and GPG keys), `git@github.com:you/notes.git` 주소로 복제합니다.
- **자격 증명 관리자:** Git for Windows와 Mac의 키체인은 터미널에서 처음 `git pull`을 실행한 뒤 비밀번호나 토큰을 기억합니다.

## iPhone, iPad, Android에서 {#on-iphone-ipad-and-android}

모바일 앱에는 Git을 설치할 필요가 없습니다. 동기화 기능이 들어 있습니다.

### GitHub로 로그인 {#sign-in-with-github}

1. 설정 → **노트 보관 위치** → **Git 저장소**를 엽니다.
2. **GitHub로 로그인**을 누른 다음 **코드 복사 후 GitHub 열기**를 누릅니다.
3. GitHub 페이지에 코드를 붙여넣고 접근을 허용합니다. Washi는 기다렸다가 자동으로 계속합니다.
4. 노트용 저장소를 고르거나, **새 저장소**를 눌러 새로 만듭니다. 비공개로 만들어도 됩니다.

Washi는 저장소를 기기의 폴더에 복제하고 그곳에 노트를 보관합니다.

### 다른 Git 서버 {#any-other-git-server}

**다른 서버** 또는 **직접 설정**을 고르고 다음을 입력합니다.

- **주소**: `https://…/notes.git` 또는 `git@…:you/notes.git`.
- **브랜치**: 저장소 기본 브랜치를 쓰려면 비워 둡니다.
- HTTPS 주소라면 **사용자 이름**과 **접근 토큰**: 저장소 읽기·쓰기 권한이 있는 개인 접근 토큰입니다. 토큰은 iPhone과 iPad에서는 키체인에, Android에서는 암호화되어 보관됩니다.
- SSH 주소라면 **SSH 키**: **키 생성**을 누른 다음 **공개 키 복사**를 눌러 서버에 추가합니다. GitHub에서는 Settings → SSH and GPG keys, 또는 쓰기 권한이 있는 저장소의 deploy key입니다. 이미 가진 키를 쓰려면 **개인 키 붙여넣기**를 누르고, 암호가 있으면 함께 입력합니다.
- 커밋에 쓸 **작성자 이름**과 **작성자 이메일**.

그런 다음 **복제 후 사용**을 누릅니다.

### 모바일 동기화 방식 {#how-mobile-sync-works}

- **자동으로 동기화**를 켜면 Washi를 열 때와 노트에서 나갈 때 동기화합니다.
- 설정의 **동기화** 버튼으로 언제든 동기화할 수 있습니다.
- 동기화는 내 변경 사항을 커밋하고, 서버의 변경 사항을 가져온 뒤, 내 것을 보냅니다.
- 충돌이 나도 멈추지 않습니다. 양쪽에서 바뀐 노트는 내 버전이 그대로 남고, 서버 버전은 그 옆에 `Plan (conflict 3f2a9c1).md`처럼 저장됩니다. 둘을 비교해 남길 내용을 정한 뒤 사본을 지우세요.
- 서버의 SSH 키가 이전과 다르면, 가짜 서버로부터 보호하기 위해 Washi는 연결을 거부하고 그 사실을 알립니다.

## Git 없이 {#without-git}

- **iCloud Drive**(iPhone, iPad, Mac): iOS에서는 설정 → 노트 보관 위치 → **iCloud Drive**를 고릅니다. Mac에서는 파일 → 폴더 열기로 iCloud Drive 폴더를 Washi에서 엽니다.
- **동기화되는 모든 폴더**: Dropbox, OneDrive, Google Drive, Syncthing 폴더는 컴퓨터의 다른 폴더와 똑같이 동작합니다. 파일 → 폴더 열기로 여세요.
