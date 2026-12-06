---
title: Washi에서 Markdown 쓰기: 문법과 예제
description: Washi에서 제목, 목록, 할 일, 표, 코드, 수식, 다이어그램, 링크, 위키 링크, 그림, 각주, 알림을 쓰는 방법을 예제로 알아봅니다.
nav: Markdown으로 쓰기
h1: Markdown으로 쓰기
lead: Markdown을 입력하면 Washi가 바로 서식을 적용합니다. 파일에는 Markdown이 그대로 남아 다른 앱에서도 읽을 수 있습니다.
---

## 동작 방식 {#how-it-works}

Washi에는 별도의 미리보기가 없습니다. 줄 맨 앞에 `## `를 입력하면 그 줄이 곧바로 제목이 됩니다. `**bold**`를 닫으면 별표가 사라지고 단어가 굵게 바뀝니다. 별표를 그대로 두고 싶었다면 <kbd>cmd-z</kbd> 한 번으로 입력한 글자가 돌아옵니다.

Markdown을 입력하지 않고 단축키와 포맷 메뉴로 서식을 적용할 수도 있습니다. 원본 Markdown을 보고 편집하려면 <kbd>cmd-/</kbd>를 눌러 [소스 모드](/docs/views/#source-mode)로 전환하세요.

## 텍스트 {#text}

| 입력 | 결과 | 또는 단축키 |
|---|---|---|
| `**bold**` | **굵게** | <kbd>cmd-b</kbd> |
| `*italic*` | *기울임* | <kbd>cmd-i</kbd> |
| `~~struck~~` | 취소선 | <kbd>cmd-shift-x</kbd> |
| 양쪽에 백틱 하나씩 | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | 하이라이트 | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (위 첨자) | |
| `H~2~O` | H₂O (아래 첨자, 설정에서 켠 경우) | |
| `[Washi](https://washi.malikov.tech)` | 링크 | <kbd>cmd-k</kbd> |

텍스트를 선택한 채 `*`, `` ` `` 또는 `~`를 입력하면 선택 영역이 그 기호로 감싸집니다. 괄호와 따옴표도 선택 영역을 감쌉니다.

<kbd>shift-enter</kbd>는 같은 단락 안에서 새 줄을 시작합니다.

## 제목 {#headings}

줄 맨 앞에 `#`를 1~6개 입력하고 공백을 넣습니다.

```markdown
# 제목 1
## 제목 2
### 제목 3
```

또는 <kbd>cmd-1</kbd>부터 <kbd>cmd-6</kbd>까지 누릅니다. <kbd>cmd-alt-0</kbd>은 제목을 일반 텍스트로 되돌립니다. 제목은 사이드바의 개요(<kbd>cmd-shift-2</kbd>)에 나타나며, 클릭하면 그 위치로 이동합니다.

## 목록과 할 일 {#lists-and-tasks}

| 줄 맨 앞에 입력 | 결과 |
|---|---|
| `- ` 또는 `* ` 또는 `+ ` | 글머리 기호 목록 |
| `1. ` | 번호 매기기 목록 |
| `[ ] ` 또는 `- [ ] ` | 체크하지 않은 할 일 |
| `[x] ` | 체크한 할 일 |
| `> ` | 인용 |
| `---`와 <kbd>enter</kbd> | 가로선 |

- <kbd>tab</kbd>은 목록 항목을 들여쓰고, <kbd>shift-tab</kbd>은 다시 내어 씁니다.
- 빈 항목에서 <kbd>enter</kbd>를 누르면 목록이 끝납니다.
- 체크박스를 클릭하면 체크됩니다.
- 포맷 메뉴 단축키: 글머리 기호 목록 <kbd>cmd-alt-u</kbd>, 번호 매기기 목록 <kbd>cmd-alt-o</kbd>, 작업 목록 <kbd>cmd-alt-x</kbd>, 인용 <kbd>cmd-alt-q</kbd>.

## 알림 {#alerts}

GitHub 스타일 알림은 첫 줄에 레이블이 있는 인용입니다.

```markdown
> [!TIP]
> F9를 누르면 타자기 모드에서 나갑니다.
```

레이블은 `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`입니다. 각각 고유한 색으로 표시됩니다.

## 표 {#tables}

머리글 행을 입력하고 <kbd>enter</kbd>를 누릅니다.

```markdown
| 이름 | 가격 |
```

Washi가 그 머리글과 빈 행 하나로 표를 만듭니다. <kbd>cmd-alt-t</kbd>로 표를 삽입할 수도 있습니다. 그다음에는:

- <kbd>tab</kbd>과 <kbd>shift-tab</kbd>으로 셀 사이를 이동합니다. 마지막 셀에서 <kbd>tab</kbd>을 누르면 행이 추가됩니다.
- <kbd>cmd-alt-up</kbd>과 <kbd>cmd-alt-down</kbd>은 위나 아래에 행을 삽입합니다.
- <kbd>cmd-alt-left</kbd>와 <kbd>cmd-alt-right</kbd>는 왼쪽이나 오른쪽에 열을 삽입합니다.
- <kbd>cmd-alt-backspace</kbd>는 행이나 열을 삭제합니다.
- 행 옆이나 열 위의 핸들을 누르면 삽입, 삭제, 열 정렬 메뉴가 열립니다.
- <kbd>cmd-enter</kbd>는 표에서 나와 표 다음 줄로 이동합니다.

Excel, Numbers, Google Sheets에서 복사한 셀은 표로 붙여넣어집니다.

## 코드 {#code}

백틱 세 개와 언어 이름을 입력하고 <kbd>enter</kbd>를 누릅니다.

````markdown
```python
print("hello")
```
````

또는 <kbd>cmd-alt-c</kbd>를 누릅니다. 코드는 언어에 맞게 색이 입혀집니다. 커서가 코드 블록 안에 있으면 모서리에 언어 버튼이 나타납니다. 줄 번호는 [설정](/docs/settings/#typing)에서 켤 수 있습니다.

코드 블록에서 나가려면 비어 있는 마지막 줄에서 <kbd>enter</kbd>를 누르거나, 노트 끝에서 아래쪽 화살표를 누릅니다.

## 수식 {#math}

수식은 LaTeX 문법으로 쓰고 KaTeX로 그립니다.

```markdown
인라인: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd>는 수식 블록을 삽입합니다. 화학식은 `\ce{…}`로 씁니다. 예: `$\ce{H2O}$`.

## 다이어그램 {#diagrams}

Mermaid 코드 블록은 다이어그램으로 그려집니다.

````markdown
```mermaid
graph LR
  아이디어 --> 초안 --> 완료
```
````

순서도, 시퀀스 다이어그램, 간트 차트, 파이 차트 등 다른 Mermaid 유형도 모두 됩니다.

## 링크 {#links}

- 텍스트를 선택하고 <kbd>cmd-k</kbd>를 누르면 링크가 추가됩니다. 커서가 링크 안에 있으면 작은 패널에 주소가 표시되고, <kbd>cmd-k</kbd>로 편집할 수 있습니다.
- 링크를 <kbd>cmd|ctrl</kbd>-클릭하거나, 커서를 링크 안에 두고 <kbd>cmd-enter</kbd>를 누르면 링크를 엽니다.
- 다른 노트로 가는 링크는 현재 노트 기준의 상대 경로입니다: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)`는 노트를 그 제목 위치에서 엽니다. `[Ideas](ideas)`는 `ideas.md`를 찾습니다.
- `[Up](#top)`은 같은 노트 안의 제목으로 이동합니다.
- 다른 파일로 가는 링크는 그 파일에 맞는 앱에서 엽니다.

### 위키 링크 {#wiki-links}

노트 이름을 이중 대괄호로 감싸면 폴더 안 어디에 있든 그 노트로 링크됩니다.

```markdown
[[계획]], [[계획#2단계]] 또는 [[계획|그 계획]]을 참고하세요.
```

`[[`를 입력하면 폴더의 노트 목록이 나타납니다. 그 이름의 노트가 없으면 링크를 따라갈 때 새로 만들어집니다. 내보내기에서는 위키 링크가 일반 링크로 바뀝니다.

## 그림 {#pictures}

```markdown
![키보드 위의 고양이](assets/cat.jpg)
```

- 그림을 노트에 끌어다 놓으면 노트 옆의 `assets` 폴더로 복사되고 링크가 걸립니다.
- 그림을 클릭하면 크기(원본, 또는 본문 너비의 25~100%)와 설명을 정할 수 있습니다.
- 웹에 있는 그림은 **assets에 저장**으로 `assets`에 저장해 두면 노트를 오프라인에서도 볼 수 있습니다.

## 각주와 목차 {#footnotes-and-contents}

```markdown
Washi는 평범한 파일로 저장합니다.[^1]

[^1]: 정확히는 Markdown 파일입니다.
```

`[TOC]`만 있는 줄에는 제목으로 만든 목차가 표시됩니다.

## HTML {#html}

README 파일에서 쓰는 HTML은 GitHub에서처럼 그려집니다: `<p align="center">`, `<img width="200">`, `<details>`와 `<summary>`, `<kbd>`, `<b>`, `<br>`, 링크, 표. `<video>`, `<audio>`, `<iframe>`은 클릭하면 열리는 카드로 표시됩니다. HTML 블록을 클릭하면 소스를 편집할 수 있습니다.

## 입력 도우미 {#typing-help}

다음 기능은 모두 [설정](/docs/settings/#typing)에서 끌 수 있습니다.

| 기능 | 예 |
|---|---|
| 괄호와 따옴표 닫기 | `(`를 입력하면 `)`가 추가되고, `"`를 입력하면 닫는 따옴표가 추가됩니다 |
| 스마트 구두점 | `--`는 —로, `...`는 …로, `"text"`는 “text”로 바뀝니다 |
| 이모지 단축 코드 | `:smile:`은 😄로 바뀌고, `:sm`을 입력하면 목록이 나타납니다 |
| 맞춤법 검사 | 철자가 틀린 단어에 빨간 점이 찍히고, 오른쪽 클릭하면 제안이 나옵니다 |

스마트 구두점은 코드 안의 텍스트를 바꾸지 않습니다.

## 붙여넣기 {#pasting}

- Word, Google Docs, Pages 또는 웹 페이지에서 복사한 텍스트는 깔끔한 Markdown으로 붙여넣어집니다.
- <kbd>cmd-shift-v</kbd>는 서식 없이 일반 텍스트로 붙여넣습니다.
- Washi에서 복사하면 다른 앱에는 서식 있는 텍스트로 전달됩니다.
