---
title: Washiのよくある質問：すぐにできる解決法と使い方
description: Washiのよくある質問：タイプライターモードやフォーカスモードの終了、サイドバーの復帰、Markdownの表示、書式の取り消し、ファイル、同期、書き出しなど。
nav: よくある質問
h1: よくある質問
lead: よく寄せられる質問への短い回答です。ショートカットはお使いのシステムに合わせて表示されます。
faq: true
---

## 何かが消えた {#something-disappeared}

### タブ、サイドバー、ステータスバーが消えました。どうすれば戻りますか？ {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

タイプライターモードになっています。<kbd>escape</kbd>か<kbd>f9</kbd>を押すか、ウインドウ右上の薄いボタンをクリックすると終了します。[タイプライターモード](/docs/views/#typewriter-mode)をご覧ください。

### 1つの段落以外がすべて薄くなっています。どうすれば元に戻りますか？ {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

フォーカスモードです。<kbd>f8</kbd>を押すか、表示 → フォーカスモードを選びます。

### サイドバーが消えました。どうすれば再表示できますか？ {#the-sidebar-is-gone-how-do-i-show-it-again}

<kbd>cmd-\</kbd>を押すか、表示 → サイドバーを表示/非表示を選びます。タブも消えている場合は、先に<kbd>escape</kbd>を押してください。

### 書式の代わりに`#`、`**`、`|`が見えます。どうすれば戻りますか？ {#i-see-and-instead-of-formatting-how-do-i-go-back}

ノートがソースモードになっています。<kbd>cmd-/</kbd>を押すと、整った表示に戻ります。`.txt`、`.json`、`.html`など、Markdownではないファイルは常にソースとして開きます。

### 文字が急にとても大きく、またはとても小さくなりました。 {#the-text-suddenly-got-very-big-or-very-small}

<kbd>cmd-0</kbd>を押すと実際のサイズに戻ります。サイズをずっと変えておくには、設定 → 文字サイズを使います。

### アシスタントのパネルが邪魔です。 {#the-assistant-panel-is-in-the-way}

<kbd>cmd-shift-a</kbd>を押すと隠れます。

## 書く {#writing}

### `**`や`#`を入力しましたが、書式ではなく文字として残したいです。 {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

書式に変わった直後に<kbd>cmd-z</kbd>を押します。1回の取り消しで、入力したとおりの文字に戻ります。

### コードブロックから抜けるには？ {#how-do-i-get-out-of-a-code-block}

ブロックの空の最終行で<kbd>enter</kbd>を押すか、ノートの末尾で下矢印キーを押します。

### 表から抜けるには？ {#how-do-i-get-out-of-a-table}

<kbd>cmd-enter</kbd>を押します。カーソルが表の次の行へ移動します。

### リストを終えるには？ {#how-do-i-end-a-list}

空の項目で<kbd>enter</kbd>を押します。

### 新しい段落にせずに改行するには？ {#how-do-i-make-a-line-break-without-a-new-paragraph}

<kbd>shift-enter</kbd>を押します。

### 見出しを通常のテキストに戻すには？ {#how-do-i-turn-a-heading-back-into-normal-text}

<kbd>cmd-alt-0</kbd>を押すか、フォーマット → 段落を選びます。

### 入力中にダッシュや引用符が変わってしまいます。止めるには？ {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

設定 → **スマート句読点**をオフにします。機能は残して引用符の種類だけを変えるには、設定 → **引用符**を使います。変わった直後なら、<kbd>cmd-z</kbd>でその箇所だけを元に戻せます。

### 括弧を入力すると、もう1つ追加されます。止めるには？ {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

設定 → **括弧と引用符を閉じる**をオフにします。

### `H~2~O`が取り消し線や普通のテキストになります。下付き文字にするには？ {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

設定 → **下付き文字 ~x~** をオンにします。GitHubは単独の`~`を取り消し線として扱うため、初期値はオフです。

### 書式なしで貼り付けるには？ {#how-do-i-paste-without-formatting}

<kbd>cmd-shift-v</kbd>を押します。

### 単語に赤い下線が付きます。スペルチェックをオフにするには？ {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

設定 → **スペルチェック**をオフにします。1つの単語だけを受け入れるには、その単語を右クリックして**スペルを学習**を選びます。

### Linuxでスペルチェックが動きません。 {#spell-checking-doesnt-work-on-linux}

WashiはシステムのHunspell辞書を使います。使う言語の辞書をインストールし（例：`sudo apt install hunspell-en-us hunspell-ru`）、Washiを再起動してください。

## ファイル {#files}

### ノートはどこに保存されますか？ {#where-are-my-notes-saved}

保存した場所です。Washiは自分のフォルダにある普通の`.md`ファイルを扱います。新しいノートは、初めて<kbd>cmd-s</kbd>を押したときに保存場所を尋ねます。ノートが隠れたデータベースに保存されることはありません。

### 保存せずに終了してしまいました。テキストは失われましたか？ {#i-quit-without-saving-is-my-text-lost}

いいえ。未保存のタブは保持され、次にWashiを起動したときに戻ってきます。クラッシュしたあとでも同じです。

### 開いているノートがディスク上で変更されました。どうなりますか？ {#a-note-changed-on-disk-while-i-had-it-open-what-now}

未保存の編集がなければ、Washiが新しいバージョンを自動で読み込みます。未保存の編集がある場合は、バーが表示されて選択を求めます：**ディスクから読み込む**はディスク上のファイルを使い、**自分のバージョンを残す**は自分の編集を残します。

### ダブルクリックでMarkdownファイルをWashiで開くには？ {#how-do-i-make-washi-open-markdown-files-on-double-click}

それを勧めるバーで**デフォルトにする**をクリックするか、設定 → ファイル → Markdown ファイルを開きます。

### ノートにドロップした画像はどこに保存されますか？ {#where-do-pictures-go-when-i-drop-them-into-a-note}

ノートの隣の`assets`フォルダに保存され、ノートにリンクが入ります。ノートとその画像はいつも一緒です。

### どこにあるか覚えていないノートを探すには？ {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

ノートのあるフォルダをサイドバーで開き、<kbd>cmd-p</kbd>で名前から探すか、<kbd>cmd-shift-f</kbd>ですべてのノートの本文を検索します。

### 設定とショートカットはどこに保存されていますか？ {#where-are-the-settings-and-shortcuts-stored}

データフォルダです：Macでは`~/Library/Application Support/dev.malikov.washi`、Windowsでは`%APPDATA%\dev.malikov.washi`、Linuxでは`~/.local/share/dev.malikov.washi`。[データフォルダ](/docs/settings/#data-folder)をご覧ください。

### すべての設定をリセットするには？ {#how-do-i-reset-all-settings}

Washiを終了し、データフォルダから`settings.json`を削除して、Washiを再び起動します。ショートカットだけをリセットするには、設定のショートカットページで**すべてリセット**を使います。

## ショートカット {#shortcuts}

### ショートカットを変更するには？ {#how-do-i-change-a-shortcut}

設定 → ショートカットでコマンドを見つけ、**変更**をクリックして新しいキーを押します。[ショートカットを変更する](/docs/shortcuts/#change-a-shortcut)をご覧ください。

### ショートカットが効きません。 {#a-shortcut-doesnt-work}

ほかのアプリが先にそのキーを使っているか、Washiの別のコマンドが同じキーを使っている可能性があります。設定 → ショートカットでは、そうしたキーに「ほかでも使用中」と表示されます。書式のショートカットはソースモードでは効かないので、<kbd>cmd-/</kbd>を押してソースモードを終了してください。

### キーボードでF8とF9が効きません。 {#f8-and-f9-dont-work-on-my-keyboard}

多くのノートパソコンでは、Fキーが画面の明るさや音量の操作に割り当てられています。Fnを押しながら押すか、設定 → ショートカットで、タイプライターモードとフォーカスモードに別のキーを割り当ててください。タイプライターモードの終了には、<kbd>escape</kbd>も使えます。

## 同期とGit {#sync-and-git}

### パソコンとスマートフォンで同じノートを使うには？ {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

ノートをGitリポジトリに置いて[Git同期](/docs/git/)を使うか、Appleデバイス同士ならiCloud Driveに置きます。

### 「Gitがインストールされていません」と表示されます。どうすればいいですか？ {#git-isnt-installed-what-do-i-do}

Gitをインストールします：Macではターミナルで`xcode-select --install`を実行し、WindowsではGit for Windowsを、Linuxでは`git`パッケージをインストールします。

### 「Gitがリモートにサインインできませんでした。」と表示されます。どうすればいいですか？ {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

このコンピュータのGitは、まだリポジトリにアクセスできません。ターミナルで一度サインインしてください。たとえば`gh auth login`と`gh auth setup-git`を使うか、SSHキーを設定します。[サインイン](/docs/git/#signing-in)をご覧ください。

### プルがコンフリクトで止まりました。 {#pull-stopped-with-conflicts}

`!`の付いたノートを開き、`<<<<<<<`と`>>>>>>>`の行のあいだで残したいテキストを選び、区切り行を削除して保存し、**続行**を押します。**中止**を押すとプルを取り消します。

### スマートフォンに「(conflict …)」という名前のファイルができました。 {#my-phone-made-a-file-called-conflict}

同期する前に、ノートが2台のデバイスで変更されました。自分のバージョンはそのまま残り、もう一方は隣に保存されています。見比べて残したい内容をまとめ、コピーを削除してください。

## 書き出しとスライド {#export-and-slides}

### EPUBに書き出そうとすると、何かのダウンロードを求められます。 {#export-to-epub-asks-to-download-something}

EPUB、LaTeX、OpenDocument、RTFには、約40 MBの無料の変換ツールPandocが必要です。Washiが一度だけダウンロードして保存します。PDF、Word、HTMLには不要です。

### プリントするには？ {#how-do-i-print}

ファイル → プリントを選びます。WindowsとLinuxでは、ノートがPDFとしてシステムのビューアで開くので、そこからプリントします。

### ノートをスライドにするには？ {#how-do-i-turn-a-note-into-slides}

表示 → スライドショーを再生（<kbd>cmd-alt-p</kbd>）。`---`の行でスライドが分かれます。`---`がなければ、`#`と`##`の見出しごとにスライドが始まります。[スライド](/docs/slides/)をご覧ください。

### スライドショー中に発表者メモを見るには？ {#how-do-i-see-my-speaker-notes-during-a-slideshow}

<kbd>n</kbd>を押します。発表者メモは、スライド上のHTMLコメントです：`<!-- like this -->`。

## アシスタント {#assistant}

### アシスタントが見つからないと表示されます。 {#the-assistant-says-no-assistant-was-found}

Claude Code、Codex、Gemini CLI、Ollamaのいずれかをインストールしてサインインし、Washiを開き直してください。[アシスタント](/docs/assistant/)をご覧ください。

### Washiはノートをどこかに送信しますか？ {#does-washi-send-my-notes-anywhere}

アシスタントを使う場合だけで、その場合も、選んだAIツールにあなた自身のアカウントで送るだけです。Ollamaなら、何もコンピュータの外に出ません。Washi自体には、サーバーもアカウントもトラッキングもありません。

### アシスタントの「置き換える」ボタンが効きません。 {#the-assistants-replace-button-doesnt-work}

アシスタントの処理中にテキストが変更されたか、ノートがソースモードになっています。<kbd>cmd-/</kbd>を押してソースモードを終了するか、回答をコピーして自分で貼り付けてください。
