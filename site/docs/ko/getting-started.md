---
title: Washi 시작하기: 설치, 열기, 쓰기, 저장
description: Mac, Windows, Linux에 Washi를 설치하고, Markdown 노트 폴더를 열고, 첫 노트를 써 보세요. 저장, 탭, 빠르게 열기의 동작도 알아봅니다.
nav: 시작하기
h1: 시작하기
lead: Washi를 설치하고, 노트 폴더를 열고, 몇 분 만에 첫 노트를 써 보세요.
---

## 설치 {#install}

| 시스템 | 방법 |
|---|---|
| macOS 13 이상 | DMG를 내려받거나 `brew install --cask alexrett/tap/washi`를 실행합니다. [Mac용 Washi](/mac/)를 참고하세요. |
| Windows 10 이상, 64비트 | [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0)에서 설치하거나, 설치 프로그램 또는 포터블 `washi.exe`를 실행합니다. [Windows용 Washi](/windows/)를 참고하세요. |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 이상) | `.deb` 또는 `.rpm` 패키지를 설치하거나 압축 파일을 풉니다. [Linux용 Washi](/linux/)를 참고하세요. |
| iPhone과 iPad, iOS 17 이상 | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 이상 | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi는 모든 플랫폼에서 무료입니다. 계정도, 광고도, 추적도 없습니다.

## 노트 열기 {#open-your-notes}

Washi는 이미 디스크에 있는 파일로 작업합니다. 따로 가져올 라이브러리가 없습니다.

- **폴더.** 파일 → 폴더 열기(<kbd>cmd-shift-o</kbd>)를 고르면 사이드바에 폴더가 나타납니다. 노트를 클릭해 엽니다.
- **파일 하나.** 파일 → 열기(<kbd>cmd-o</kbd>)를 고르거나 파일을 창으로 끌어다 놓습니다.
- **최근 파일이나 폴더.** 파일 → 최근 사용 열기.
- **Mac의 터미널에서.** `open -a Washi notes.md folder/`를 실행하면 파일은 탭으로, 폴더는 사이드바에 열립니다.

이중 클릭으로 `.md` 파일을 Washi에서 열려면 “Markdown 파일을 기본적으로 Washi로 열까요?”라고 묻는 막대에서 **기본 앱으로 설정**을 클릭하거나, 설정 → 파일 → Markdown 파일을 사용하세요. **나중에**를 누르면 막대가 다시 나타나지 않지만, 설정의 버튼은 그대로 남습니다.

## 쓰기 {#write}

<kbd>cmd-n</kbd>을 눌러 새 탭을 열고 입력을 시작하세요. Markdown은 입력하는 동안 서식으로 바뀝니다.

```markdown
# 장보기 목록

- [ ] 빵
- [x] **신선한** 우유
```

여기서 `# `는 제목이, `- [ ] `는 체크박스가, `**신선한**`은 굵은 글씨가 됩니다. 파일에는 Markdown이 그대로 남으므로 다른 편집기에서도 읽을 수 있습니다. 입력할 수 있는 모든 것은 [Markdown으로 쓰기](/docs/writing/)를 참고하세요.

## 저장 {#save}

- <kbd>cmd-s</kbd>로 저장합니다. 처음 저장할 때 Washi가 이름과 폴더를 묻습니다.
- <kbd>cmd-shift-s</kbd>는 다른 이름으로 사본을 저장합니다.
- 노트에 저장하지 않은 변경 사항이 있으면 상태 막대에 **편집됨**, 디스크에 저장되면 **저장됨**이 표시됩니다.

앱을 종료해도 저장하지 않은 텍스트는 사라지지 않습니다. 저장하지 않은 탭은 보존되었다가 다음 실행 때 돌아옵니다. 충돌이 난 뒤에도 마찬가지입니다.

저장할 때 Washi는 바꾼 부분만 다시 씁니다. 손대지 않은 블록은 바이트 하나까지 그대로이므로, 다른 편집기에서 쓴 파일도 원래 스타일을 유지합니다.

Washi에서 저장하지 않은 편집 내용이 있는 동안 디스크의 노트가 바뀌면, 어느 버전을 남길지 묻는 막대가 나타납니다. **디스크에서 불러오기** 또는 **내 버전 유지**를 고르세요.

## 노트 찾기 {#find-a-note}

- **빠르게 열기**(<kbd>cmd-p</kbd>): 노트 이름의 일부를 입력하고 <kbd>enter</kbd>를 누릅니다.
- **폴더에서 검색**(<kbd>cmd-shift-f</kbd>): 사이드바에 열린 폴더의 모든 노트에서 텍스트를 찾습니다.
- **노트에서 찾기**(<kbd>cmd-f</kbd>): 입력하는 동안 일치하는 곳을 모두 강조 표시합니다.

## 탭 {#tabs}

- 노트는 저마다 자기 탭에서 열립니다. <kbd>cmd-w</kbd>로 탭을 닫습니다.
- <kbd>ctrl-tab</kbd>과 <kbd>ctrl-shift-tab</kbd>, 또는 <kbd>cmd-shift-]</kbd>와 <kbd>cmd-shift-[</kbd>로 탭 사이를 이동합니다.
- 탭을 오른쪽 클릭하거나 윈도우 메뉴를 사용하면 다른 탭, 오른쪽이나 왼쪽 탭, 또는 모든 탭을 닫을 수 있습니다.

## 다음 단계 {#next}

- [키보드 단축키](/docs/shortcuts/)
- [설정](/docs/settings/)
- [질문과 답변](/docs/faq/)
