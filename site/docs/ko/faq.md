---
title: Washi 질문과 답변: 빠른 해결과 사용법
description: Washi 빠른 답변: 타자기·포커스 모드에서 나가기, 사이드바 되찾기, 원본 Markdown 보기, 서식 취소, 파일 찾기, 동기화, 내보내기 등.
nav: 질문과 답변
h1: 질문과 답변
lead: 가장 많이 묻는 질문에 대한 짧은 답변입니다. 단축키는 사용 중인 시스템에 맞게 표시됩니다.
faq: true
---

## 무언가 사라졌어요 {#something-disappeared}

### 탭, 사이드바, 상태 막대가 사라졌어요. 어떻게 되돌리나요? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

타자기 모드가 켜져 있습니다. <kbd>escape</kbd>나 <kbd>f9</kbd>를 누르거나, 창 오른쪽 위의 흐릿한 버튼을 클릭해 나가세요. [타자기 모드](/docs/views/#typewriter-mode)를 참고하세요.

### 한 단락만 빼고 모두 흐려졌어요. 어떻게 되돌리나요? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

포커스 모드입니다. <kbd>f8</kbd>을 누르거나 보기 → 포커스 모드를 고르세요.

### 사이드바가 사라졌어요. 어떻게 다시 보이게 하나요? {#the-sidebar-is-gone-how-do-i-show-it-again}

<kbd>cmd-\</kbd>를 누르거나 보기 → 사이드바 보기/가리기를 고르세요. 탭도 사라졌다면 먼저 <kbd>escape</kbd>를 누르세요.

### 서식 대신 `#`, `**`, `|`가 보여요. 어떻게 돌아가나요? {#i-see-and-instead-of-formatting-how-do-i-go-back}

노트가 소스 모드입니다. <kbd>cmd-/</kbd>를 누르면 다시 서식대로 보입니다. `.txt`, `.json`, `.html`처럼 Markdown이 아닌 파일은 항상 소스로 열립니다.

### 글자가 갑자기 아주 커지거나 작아졌어요. {#the-text-suddenly-got-very-big-or-very-small}

<kbd>cmd-0</kbd>을 누르면 실제 크기로 돌아갑니다. 크기를 계속 바꿔 두려면 설정 → 텍스트 크기를 사용하세요.

### 어시스턴트 패널이 거슬려요. {#the-assistant-panel-is-in-the-way}

<kbd>cmd-shift-a</kbd>를 눌러 숨기세요.

## 쓰기 {#writing}

### `**`나 `#`를 서식이 아닌 텍스트로 남기고 싶어요. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

서식으로 바뀐 직후 <kbd>cmd-z</kbd>를 누르세요. 실행 취소 한 번으로 입력한 그대로 돌아옵니다.

### 코드 블록에서 어떻게 나가나요? {#how-do-i-get-out-of-a-code-block}

블록의 비어 있는 마지막 줄에서 <kbd>enter</kbd>를 누르거나, 노트 끝에서 아래쪽 화살표를 누르세요.

### 표에서 어떻게 나가나요? {#how-do-i-get-out-of-a-table}

<kbd>cmd-enter</kbd>를 누르세요. 커서가 표 다음 줄로 이동합니다.

### 목록을 어떻게 끝내나요? {#how-do-i-end-a-list}

빈 항목에서 <kbd>enter</kbd>를 누르세요.

### 새 단락 없이 줄을 바꾸려면 어떻게 하나요? {#how-do-i-make-a-line-break-without-a-new-paragraph}

<kbd>shift-enter</kbd>를 누르세요.

### 제목을 일반 텍스트로 되돌리려면 어떻게 하나요? {#how-do-i-turn-a-heading-back-into-normal-text}

<kbd>cmd-alt-0</kbd>을 누르거나 포맷 → 단락을 고르세요.

### 입력하면 대시와 따옴표가 바뀌어요. 어떻게 막나요? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

설정 → **스마트 구두점**을 끄세요. 기능은 두고 따옴표 모양만 바꾸려면 설정 → **따옴표**를 사용하세요. 바뀐 직후 <kbd>cmd-z</kbd>를 누르면 그 한 곳만 되돌립니다.

### 괄호를 입력하면 하나가 더 생겨요. 어떻게 막나요? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

설정 → **괄호와 따옴표 닫기**를 끄세요.

### `H~2~O`가 취소선이나 일반 텍스트로 보여요. 아래 첨자는 어떻게 쓰나요? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

설정에서 **아래 첨자 ~x~** 옵션을 켜세요. GitHub는 단독 `~`를 취소선으로 읽기 때문에 처음에는 꺼져 있습니다.

### 서식 없이 붙여넣으려면 어떻게 하나요? {#how-do-i-paste-without-formatting}

<kbd>cmd-shift-v</kbd>를 누르세요.

### 단어에 빨간 밑줄이 생겨요. 맞춤법 검사를 어떻게 끄나요? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

설정 → **맞춤법 검사**를 끄세요. 단어 하나만 허용하려면 그 단어를 오른쪽 클릭하고 **철자 학습**을 고르세요.

### Linux에서 맞춤법 검사가 동작하지 않아요. {#spell-checking-doesnt-work-on-linux}

Washi는 시스템의 Hunspell 사전을 씁니다. 사용하는 언어의 사전을 설치하고(예: `sudo apt install hunspell-en-us hunspell-ru`) Washi를 다시 시작하세요.

## 파일 {#files}

### 노트는 어디에 저장되나요? {#where-are-my-notes-saved}

내가 저장한 곳에 저장됩니다. Washi는 내 폴더에 있는 평범한 `.md` 파일로 작업합니다. 새 노트는 처음 <kbd>cmd-s</kbd>를 누를 때 저장할 위치를 묻습니다. 노트가 숨겨진 데이터베이스에 보관되는 일은 없습니다.

### 저장하지 않고 종료했어요. 글이 사라졌나요? {#i-quit-without-saving-is-my-text-lost}

아닙니다. 저장하지 않은 탭은 보존되었다가 다음에 Washi를 시작할 때 돌아옵니다. 충돌이 난 뒤에도 마찬가지입니다.

### 노트를 열어 둔 사이에 디스크에서 바뀌었어요. 어떻게 하나요? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

저장하지 않은 편집 내용이 없으면 Washi가 새 버전을 알아서 불러옵니다. 있으면 막대가 나타나 선택을 묻습니다. **디스크에서 불러오기**는 디스크의 파일을, **내 버전 유지**는 내 편집 내용을 남깁니다.

### 이중 클릭으로 Markdown 파일을 Washi에서 열려면 어떻게 하나요? {#how-do-i-make-washi-open-markdown-files-on-double-click}

제안하는 막대에서 **기본 앱으로 설정**을 클릭하거나, 설정 → 파일 → Markdown 파일로 가세요.

### 노트에 끌어다 놓은 그림은 어디로 가나요? {#where-do-pictures-go-when-i-drop-them-into-a-note}

노트 옆의 `assets` 폴더로 들어가고, 노트에는 링크가 걸립니다. 노트와 그림이 함께 붙어 다닙니다.

### 어디 있는지 기억나지 않는 노트는 어떻게 찾나요? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

사이드바에서 그 폴더를 연 다음, <kbd>cmd-p</kbd>로 이름을 찾거나 <kbd>cmd-shift-f</kbd>로 모든 노트의 텍스트를 검색하세요.

### 설정과 단축키는 어디에 저장되나요? {#where-are-the-settings-and-shortcuts-stored}

데이터 폴더에 저장됩니다. Mac은 `~/Library/Application Support/dev.malikov.washi`, Windows는 `%APPDATA%\dev.malikov.washi`, Linux는 `~/.local/share/dev.malikov.washi`입니다. [데이터 폴더](/docs/settings/#data-folder)를 참고하세요.

### 모든 설정을 초기화하려면 어떻게 하나요? {#how-do-i-reset-all-settings}

Washi를 종료하고, 데이터 폴더에서 `settings.json`을 삭제한 뒤, Washi를 다시 시작하세요. 단축키만 초기화하려면 설정의 단축키 페이지에서 **모두 재설정**을 누르세요.

## 단축키 {#shortcuts}

### 단축키는 어떻게 바꾸나요? {#how-do-i-change-a-shortcut}

설정 → 단축키에서 명령을 찾아 **변경**을 클릭하고 새 키를 누르세요. [단축키 바꾸기](/docs/shortcuts/#change-a-shortcut)를 참고하세요.

### 단축키가 동작하지 않아요. {#a-shortcut-doesnt-work}

다른 앱이 먼저 가져가거나, Washi의 다른 명령이 같은 키를 쓰고 있을 수 있습니다. 그런 키에는 설정 → 단축키에 “다음에서도 사용 중”이 표시됩니다. 서식 단축키는 소스 모드에서 동작하지 않습니다. <kbd>cmd-/</kbd>를 눌러 소스 모드에서 나가세요.

### 내 키보드에서 F8과 F9가 동작하지 않아요. {#f8-and-f9-dont-work-on-my-keyboard}

많은 노트북에서 F 키는 밝기와 음량을 조절합니다. Fn을 누른 채 누르거나, 설정 → 단축키에서 타자기 모드와 포커스 모드에 다른 키를 지정하세요. 타자기 모드에서 나갈 때는 <kbd>escape</kbd>도 됩니다.

## 동기화와 Git {#sync-and-git}

### 컴퓨터와 휴대폰에서 같은 노트를 쓰려면 어떻게 하나요? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

노트를 Git 저장소에 보관하고 [Git 동기화](/docs/git/)를 쓰거나, Apple 기기끼리라면 iCloud Drive에 보관하세요.

### “Git이 설치되어 있지 않습니다”라고 나와요. 어떻게 하나요? {#git-isnt-installed-what-do-i-do}

Git을 설치하세요. Mac에서는 터미널에서 `xcode-select --install`을 실행하고, Windows에서는 Git for Windows를 설치하고, Linux에서는 `git` 패키지를 설치합니다.

### “Git이 원격에 로그인할 수 없습니다”라고 나와요. 어떻게 하나요? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

이 컴퓨터의 Git이 아직 저장소에 접근할 수 없습니다. 터미널에서 한 번 로그인하세요. 예를 들어 `gh auth login`과 `gh auth setup-git`을 실행하거나 SSH 키를 설정합니다. [로그인](/docs/git/#signing-in)을 참고하세요.

### 풀이 충돌로 멈췄어요. {#pull-stopped-with-conflicts}

`!`가 표시된 노트를 열고, `<<<<<<<`와 `>>>>>>>` 줄 사이에서 남길 텍스트를 정한 뒤, 표시 줄을 지우고 저장한 다음 **계속**을 누르세요. **중단**은 풀을 취소합니다.

### 휴대폰에 “(conflict …)”라는 파일이 생겼어요. {#my-phone-made-a-file-called-conflict}

두 기기가 동기화되기 전에 양쪽에서 노트가 바뀌었습니다. 내 버전은 그 자리에 남고, 다른 버전은 그 옆에 저장되었습니다. 둘을 비교해 남길 내용을 정하고 사본을 지우세요.

## 내보내기와 슬라이드 {#export-and-slides}

### EPUB으로 내보내려고 하면 무언가를 내려받으라고 해요. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument, RTF에는 약 40MB의 무료 변환기인 Pandoc이 필요합니다. Washi는 한 번 내려받아 계속 보관합니다. PDF, Word, HTML에는 필요 없습니다.

### 프린트는 어떻게 하나요? {#how-do-i-print}

파일 → 프린트. Windows와 Linux에서는 노트가 시스템 뷰어에서 PDF로 열리므로, 그곳에서 프린트하세요.

### 노트를 슬라이드로 바꾸려면 어떻게 하나요? {#how-do-i-turn-a-note-into-slides}

보기 → 슬라이드쇼 재생(<kbd>cmd-alt-p</kbd>). `---` 줄이 슬라이드를 나누고, 이 줄이 없으면 `#`와 `##` 제목마다 슬라이드가 시작됩니다. [슬라이드](/docs/slides/)를 참고하세요.

### 슬라이드쇼 중에 발표자 노트를 보려면 어떻게 하나요? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

<kbd>n</kbd>을 누르세요. 발표자 노트는 슬라이드의 HTML 주석입니다: `<!-- like this -->`.

## 어시스턴트 {#assistant}

### 어시스턴트를 찾을 수 없다고 나와요. {#the-assistant-says-no-assistant-was-found}

Claude Code, Codex, Gemini CLI, Ollama 중 하나를 설치하고 로그인한 다음 Washi를 다시 여세요. [어시스턴트](/docs/assistant/)를 참고하세요.

### Washi가 내 노트를 어딘가로 보내나요? {#does-washi-send-my-notes-anywhere}

어시스턴트를 쓸 때만, 그것도 내가 고른 AI 도구로만 내 계정으로 보냅니다. Ollama를 쓰면 아무것도 컴퓨터 밖으로 나가지 않습니다. Washi 자체에는 서버도, 계정도, 추적도 없습니다.

### 어시스턴트의 대치 버튼이 동작하지 않아요. {#the-assistants-replace-button-doesnt-work}

어시스턴트가 작업하는 동안 텍스트가 바뀌었거나, 노트가 소스 모드입니다. <kbd>cmd-/</kbd>를 눌러 소스 모드에서 나가거나, 답변을 복사해 직접 붙여넣으세요.
