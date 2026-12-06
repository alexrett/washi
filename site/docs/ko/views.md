---
title: Washi 보기: 소스, 포커스, 타자기 모드와 테마
description: Washi의 소스 모드, 포커스 모드, 타자기 모드, 사이드바, 확대/축소, 상태 막대가 동작하는 방식과 나만의 색상 테마를 만드는 방법.
nav: 보기와 테마
h1: 보기와 테마
lead: 노트를 보는 여러 방법: 서식대로 또는 원본으로, 주변 요소와 함께 또는 글만, 밝게 또는 어둡게.
---

## 창 {#the-window}

- 위쪽의 **탭**: 열린 노트마다 하나씩.
- 왼쪽의 **사이드바**: 세 개의 탭, **파일**(<kbd>cmd-shift-1</kbd>), **개요**(<kbd>cmd-shift-2</kbd>), **검색**(<kbd>cmd-shift-f</kbd>)이 있습니다. <kbd>cmd-\</kbd>로 보이거나 가립니다. 가장자리를 끌면 너비가 바뀝니다.
- 가운데의 **노트**: [본문 너비](/docs/settings/#text) 설정만큼 넓은 단에 표시됩니다.
- 아래쪽의 **상태 막대**: 노트의 저장 여부, 단어·글자·문장 수와 읽는 시간, 그리고 소스 모드, 타자기 모드, 테마, 어시스턴트 버튼.
- 오른쪽의 **어시스턴트**: 열려 있을 때(<kbd>cmd-shift-a</kbd>).

## 소스 모드 {#source-mode}

<kbd>cmd-/</kbd>를 누르면 노트가 원본 Markdown으로 표시되어 `#`, `*`, `|`가 모두 보입니다. 다시 누르면 서식 보기로 돌아갑니다. 소스 모드가 켜져 있는 동안 상태 막대에 **소스**가 표시됩니다.

소스 모드는 탭마다 따로 적용되므로 다른 노트는 서식대로 남습니다. 서식 단축키와 포맷 메뉴는 서식 보기에서만 동작합니다.

HTML, JSON, 소스 코드처럼 Markdown이 아닌 파일은 항상 소스 모드로 열립니다. Washi는 이런 파일을 Markdown으로 다시 쓰지 않습니다.

## 타자기 모드 {#typewriter-mode}

<kbd>f9</kbd>로 타자기 모드를 켜고 끕니다. 보기 → 타자기 모드와 상태 막대의 버튼으로도 할 수 있습니다.

타자기 모드에서는:

- 입력 중인 줄이 타자기처럼 창 가운데에 머뭅니다.
- 탭, 사이드바, 상태 막대, 어시스턴트가 숨겨져 텍스트만 남습니다.

> **모두 되돌리려면 F9를 다시 누르세요.** Mac에서는 메뉴 막대의 보기 → 타자기 모드도 됩니다. Windows와 Linux에서는 메뉴가 탭과 함께 숨겨지므로 F9로 나가야 합니다.

## 포커스 모드 {#focus-mode}

<kbd>f8</kbd>을 누르면 지금 쓰고 있는 단락만 빼고 모든 단락이 흐려집니다. 다시 누르면 나머지가 돌아옵니다. 보기 → 포커스 모드에도 있습니다.

포커스 모드와 타자기 모드는 함께 쓸 수 있습니다. 둘 다 켜면 가운데에 밝은 단락 하나만 있는 화면이 됩니다.

## 확대/축소 {#zoom}

| 동작 | 단축키 |
|---|---|
| 확대 | <kbd>cmd-=</kbd> |
| 축소 | <kbd>cmd--</kbd> |
| 실제 크기 | <kbd>cmd-0</kbd> |

확대/축소는 노트에만 적용되며, 탭과 사이드바의 크기는 그대로입니다. 계속 유지되는 변경을 원하면 [텍스트 크기](/docs/settings/#text)를 설정하세요.

## 라이트와 다크 {#light-and-dark}

<kbd>cmd-shift-l</kbd> 또는 상태 막대의 해와 달 버튼으로 라이트 테마와 다크 테마를 전환합니다. 시스템을 따르거나 한쪽만 쓰려면 설정 → 테마에서 고르세요.

## 사용자 테마 {#custom-themes}

테마는 [데이터 폴더](/docs/settings/#data-folder)의 `themes` 폴더에 있는 JSON 파일입니다. Washi는 실행 중에도 이 폴더를 읽으므로, 파일을 저장하면 그 테마가 설정 → 테마에 나타납니다.

소스 코드에 있는 예제 [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json)에서 시작하세요. 파일 하나에 여러 테마를 담습니다.

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode`는 `light` 또는 `dark`입니다.
- `colors`에는 16진수 색을 씁니다. `#C2410C33`처럼 여덟 자리 색은 일부 투명합니다.
- 지정하지 않은 색은 그 모드의 기본 색이 됩니다.
- 예제 파일에는 `title_bar.background`부터 `primary.background`까지 모든 색 이름이 나와 있습니다.

## 맞춤법 {#spelling}

철자가 틀린 단어에는 빨간 점이 찍힙니다. 단어를 오른쪽 클릭하면 제안, **철자 학습**, **철자 무시**가 나옵니다. 끄려면 설정 → [맞춤법 검사](/docs/settings/#typing)를 사용하세요.
