---
title: Washi 설정: 모든 옵션을 예제와 함께 설명
description: Washi의 모든 설정과 기본값, 바뀌는 내용: 테마, 서체, 텍스트 크기, 본문 너비, 입력 도우미, 따옴표, 슬라이드, 어시스턴트, 파일.
nav: 설정
h1: 설정
lead: Washi 설정의 모든 옵션과 처음 값, 그리고 무엇이 바뀌는지 알아봅니다.
---

설정은 <kbd>cmd-,</kbd>로 열거나, Mac에서는 Washi 메뉴, Windows와 Linux에서는 ☰ 메뉴에서 엽니다. 변경 사항은 즉시 적용되며 저장 버튼은 없습니다. 설정에는 두 페이지가 있습니다. 여기서 설명하는 **일반**, 그리고 [키보드 단축키](/docs/shortcuts/#change-a-shortcut)에서 설명하는 **단축키**입니다.

## 모양 {#appearance}

| 설정 | 기본값 | 하는 일 |
|---|---|---|
| 테마 | 시스템 | **시스템**은 컴퓨터의 라이트 또는 다크 모드를 따릅니다. **라이트**와 **다크**는 한쪽으로 고정합니다. themes 폴더의 사용자 테마도 여기에 나타납니다. |
| 언어 | 시스템 | 메뉴와 메시지의 언어. Washi는 34개 언어를 지원합니다. |

<kbd>cmd-shift-l</kbd>로 언제든 라이트와 다크를 전환할 수 있습니다. 나만의 테마를 만들려면 [사용자 테마](/docs/views/#custom-themes)를 참고하세요.

## 텍스트 {#text}

| 설정 | 기본값 | 하는 일 |
|---|---|---|
| 본문 서체 | 시스템 | 노트 텍스트의 서체. 컴퓨터에 설치된 어떤 서체든 됩니다. |
| 코드 서체 | 시스템 고정폭 | 코드 블록, 인라인 코드, 소스 모드의 서체. |
| 텍스트 크기 | 16 | 100% 확대/축소 기준의 텍스트 크기(포인트), 10~32. |
| 본문 너비 | 48 | 텍스트 단의 너비(em), 30~120. 1em에는 영문자가 약 두 개 들어가므로, 48이면 한 줄에 영문자 약 96자가 들어갑니다. |

예: 텍스트 크기 18, 본문 너비 40으로 하면 글자가 커지고 줄이 짧아져 큰 화면에서 읽기 편합니다. 확대/축소(<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>)는 이 설정을 바꾸지 않고 노트 크기만 잠시 바꿉니다.

## 입력 {#typing}

| 설정 | 기본값 | 하는 일 | 예 |
|---|---|---|---|
| 코드 블록의 줄 번호 | 끔 | 모든 코드 블록의 줄에 번호를 붙입니다. | |
| 위 첨자 ^x^ | 켬 | 캐럿 기호 사이의 텍스트를 위로 올려 표시합니다. 내보내면 `<sup>`가 됩니다. | `x^2^` → x² |
| 아래 첨자 ~x~ | 끔 | 물결표 하나 사이의 텍스트를 아래로 내려 표시합니다. GitHub는 단독 `~`를 취소선으로 읽기 때문에 처음에는 꺼져 있습니다. | `H~2~O` → H₂O |
| 괄호와 따옴표 닫기 | 켬 | 여는 괄호나 따옴표를 입력하면 닫는 쪽이 추가됩니다. 텍스트를 선택한 상태에서는 텍스트를 감싸고, `*`, `` ` ``, `~`는 서식을 적용합니다. | `(` → `()` |
| 스마트 구두점 | 켬 | 타자기식 기호를 인쇄용 기호로 바꿉니다. 코드 안에서는 바꾸지 않습니다. | `--` → —, `...` → …, `it's` → it’s |
| 따옴표 | 언어에 따라 | 스마트 구두점이 입력하는 따옴표. | 아래 참고 |
| 이모지 단축 코드 | 켬 | 콜론 사이의 코드를 이모지로 바꾸고, 입력하는 동안 목록을 보여 줍니다. | `:tada:` → 🎉 |
| 맞춤법 검사 | 켬 | 철자가 틀린 단어에 빨간 점 밑줄을 긋습니다. 오른쪽 클릭하면 제안, **철자 학습**, **철자 무시**가 나옵니다. | |

### 따옴표 {#quotes}

| 선택 | `"quote"`를 입력하면 |
|---|---|
| 언어에 따라 | 아래 목록에 따라 Washi 언어의 따옴표 |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| 곧은 따옴표 | "quote", 바뀌지 않음 |

**언어에 따라**는 노트의 언어가 아니라 Washi 메뉴의 언어(설정 → 언어)를 따릅니다. 러시아어, 우크라이나어, 프랑스어, 스페인어, 이탈리아어, 포르투갈어, 카탈루냐어, 그리스어, 노르웨이어, 아랍어, 페르시아어, 베트남어는 « »를 씁니다. 독일어, 체코어, 슬로바키아어, 폴란드어, 루마니아어, 크로아티아어, 헝가리어, 덴마크어, 불가리아어, 리투아니아어는 „ “를 씁니다. 나머지 언어는 모두 “ ”를 씁니다.

### 맞춤법 사전 {#spelling-dictionaries}

- **macOS**는 Mac 자체 사전을 씁니다. 학습한 단어는 다른 Mac 앱과 공유됩니다.
- **Windows**는 Windows 자체 맞춤법 검사기를 쓰며, Windows 설정에 추가한 언어에 적용됩니다.
- **Linux**는 `/usr/share/hunspell` 등의 폴더에 있는 Hunspell 사전을 씁니다. 사용하는 언어의 사전을 설치하세요. 예: `sudo apt install hunspell-de-de` 또는 `sudo dnf install hunspell-de`.

문자 체계마다 그 언어로 검사하므로, 한 노트에 러시아어와 영어가 섞여 있어도 둘 다 검사됩니다.

## 슬라이드 {#slides}

모든 슬라이드쇼의 기본값입니다. 프레젠테이션의 프런트 매터에 있는 설정이 우선합니다. [슬라이드](/docs/slides/)를 참고하세요.

| 설정 | 기본값 | 하는 일 |
|---|---|---|
| 테마 | 클래식 | **클래식**, **따뜻한(Gaia)**, **가운데(Uncover)**: Marp의 세 가지 테마. |
| 어두운 슬라이드 | 끔 | 어두운 슬라이드에 밝은 텍스트. 이때 `invert` 클래스가 있는 슬라이드는 밝아집니다. |
| 크기 | 16:9 | 16:9 또는 4:3. |
| 슬라이드 서체 | 본문과 같음 | 슬라이드 전용 서체. |
| 슬라이드 번호 | 켬 | 각 슬라이드 모서리의 번호. |
| 머리글 | 비어 있음 | 모든 슬라이드 위쪽의 텍스트. `{title}`은 노트 이름으로 바뀝니다. |
| 바닥글 | 비어 있음 | 모든 슬라이드 아래쪽의 텍스트. `{title}`은 머리글과 같습니다. |

예: `Q4 review.md`라는 노트에서 바닥글을 `{title} · ACME`로 하면 모든 슬라이드에 “Q4 review · ACME”가 표시됩니다.

## 어시스턴트 {#assistant}

| 설정 | 기본값 | 하는 일 |
|---|---|---|
| 어시스턴트 | 자동 | 사용할 AI 도구: Claude Code, Codex, Gemini CLI 또는 Ollama. **자동**은 컴퓨터에서 처음 찾은 도구를 씁니다. |
| … 모델 | 비어 있음 | 그 도구에 쓸 모델 이름. 비워 두면 도구 자체의 기본값을 씁니다. |

텍스트는 내가 고른 도구로만 전송됩니다. [어시스턴트](/docs/assistant/)를 참고하세요.

## 파일 {#files}

| 설정 | 하는 일 |
|---|---|
| Markdown 파일 | 이중 클릭했을 때 Washi가 `.md` 파일을 여는지 보여 주고, 기본 앱으로 설정하는 버튼을 제공합니다. Washi가 이를 확인할 수 있는 시스템에서만 표시됩니다. |
| Pandoc | Pandoc이 설치되어 있는지 보여 주고, 다운로드 버튼을 제공합니다. Pandoc은 EPUB, LaTeX, OpenDocument, RTF로 내보낼 때만 필요합니다. |

## 데이터 폴더 {#data-folder}

설정, 단축키, 사용자 테마, 저장하지 않은 탭은 한 폴더에 보관됩니다.

| 시스템 | 폴더 |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

폴더 안에는:

- `settings.json`: 이 페이지의 설정.
- `keymap.json`: 직접 지정한 단축키. [keymap.json](/docs/shortcuts/#keymapjson)을 참고하세요.
- `themes/`: 사용자 테마.

기본 설정으로 다시 시작하려면 Washi를 종료하고 `settings.json`을 삭제하세요. 파일을 읽을 수 없으면 Washi는 기본값으로 시작하고, 손상된 파일은 `settings.json.bad`로 남겨 둡니다.

### settings.json {#settingsjson}

Washi가 닫혀 있을 때 이 파일을 직접 편집할 수 있습니다. 모든 키는 선택 사항입니다.

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` 또는 사용자 테마 이름.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` 또는 `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null`은 시스템의 선택 또는 자동을 뜻합니다.
- `offer_default_app`: `false`로 하면 Markdown 파일을 Washi로 열도록 제안하는 막대를 숨깁니다.

### 테스트용 별도 설정 {#separate-settings-for-testing}

환경 변수 `WASHI_SESSION_DIR`를 다른 폴더로 지정하면 Washi가 별도의 설정과 저장하지 않은 탭으로 실행됩니다. 예를 들어 내 설정을 건드리지 않고 새 빌드를 시험해 볼 때 씁니다.

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
