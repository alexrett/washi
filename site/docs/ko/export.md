---
title: Washi에서 Markdown을 PDF, Word, HTML, EPUB로 내보내기
description: Washi 노트를 PDF, Word, HTML, 슬라이드, EPUB, LaTeX, OpenDocument, RTF로 내보내고, 프린트하고, 공유하고, 서식 있는 텍스트로 복사하는 방법.
nav: 내보내기, 프린트, 공유
h1: 내보내기, 프린트, 공유
lead: 노트를 그림, 수식, 다이어그램과 함께 PDF, Word 문서, 웹 페이지 또는 전자책으로 만듭니다.
---

## 내보내기 {#export}

파일 → 내보내기에서 형식을 고르세요. Washi가 파일을 저장할 위치를 묻습니다.

| 형식 | 메뉴 항목 | 참고 |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | 노트와 같은 모양으로 조판하고 페이지를 나눕니다. |
| Word | Word (.docx)… | Word, Pages, Google Docs, LibreOffice에서 열립니다. |
| HTML | HTML… | 어떤 브라우저에서든 열거나 사이트에 올릴 수 있는 웹 페이지 하나. |
| 슬라이드 | 슬라이드(PDF)… | 노트를 슬라이드쇼로, 한 페이지에 슬라이드 하나씩. [슬라이드](/docs/slides/)를 참고하세요. |
| EPUB | EPUB (Pandoc)… | Apple Books, Kobo 등의 리더기용 전자책. |
| LaTeX | LaTeX (Pandoc)… | LaTeX용 `.tex` 파일. |
| OpenDocument | OpenDocument (Pandoc)… | LibreOffice용 `.odt` 파일. |
| RTF | RTF (Pandoc)… | 오래된 워드 프로세서용 서식 있는 텍스트. |

모든 내보내기에는 그림, 수식, Mermaid 다이어그램, 표, 각주, `[TOC]` 목차가 들어갑니다. 위키 링크는 일반 링크가 됩니다.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument, RTF는 무료 변환기인 [Pandoc](https://pandoc.org)으로 만듭니다. 이 중 하나를 처음 고르면 Washi가 약 40MB인 Pandoc을 내려받겠다고 제안하고, 받은 뒤에는 계속 보관합니다. 설정 → 파일 → Pandoc에서 미리 받아 둘 수도 있습니다.

PDF, Word, HTML, 슬라이드에는 Pandoc이 필요 없습니다.

## 프린트 {#print}

파일 → 프린트는 PDF 내보내기와 같은 방식으로 노트를 조판합니다.

- **macOS**에서는 익숙한 프린트 대화상자가 나타나며, 여기서 PDF로 저장할 수도 있습니다.
- **Windows와 Linux**에서는 시스템의 PDF 뷰어에서 PDF가 열리므로, 그곳에서 프린트하세요.

## 공유 {#share}

Mac에서는 파일 → 공유로 시스템 공유 메뉴를 통해 노트를 보냅니다. 메일, 메시지, AirDrop, 메모 등 여러 앱으로 보낼 수 있습니다.

## 복사와 붙여넣기 {#copy-and-paste}

- Washi에서 텍스트를 복사하면 다른 앱에는 서식 있는 텍스트로 전달됩니다. 굵은 글씨는 Mail, Word, Google Docs에서도 굵게 남습니다.
- Word, Google Docs, Pages 또는 웹 페이지에서 붙여넣으면 페이지의 서체와 색 없이 깔끔한 Markdown이 됩니다.
- <kbd>cmd-shift-v</kbd>는 일반 텍스트로 붙여넣습니다.

## 휴대폰과 태블릿에서 {#on-the-phone-and-tablet}

노트의 공유 버튼에는 **Markdown 파일 공유**, **PDF로 내보내기**, **Word로 내보내기**, **HTML로 내보내기**가 있습니다.
