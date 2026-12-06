# Who the Microsoft Store package belongs to: the values Partner Center
# shows under Product management -> Product identity for the reserved app
# (Store ID 9NPTHDZB5XG0, https://apps.microsoft.com/detail/9NPTHDZB5XG0,
# package family name AlexMalikov.WashiMarkdownNotes_q6tx44cxyzswt).
# The Store takes a package only if they match exactly (case, spaces and
# punctuation included). build-msix.ps1 puts them into AppxManifest.xml.
# Saved as UTF-8 with a BOM, so Windows PowerShell reads the dash too.
@{
    # Package/Identity/Name
    Name                 = 'AlexMalikov.WashiMarkdownNotes'
    # Package/Identity/Publisher
    Publisher            = 'CN=2A7C8A0F-BF40-48FF-8E7C-E33491A59D34'
    # Package/Properties/PublisherDisplayName
    PublisherDisplayName = 'Alex Malikov'
    # Package/Properties/DisplayName: the name reserved for the app, exactly
    # ("Washi" alone is taken in the Store). The Start menu and the taskbar
    # still say "Washi".
    DisplayName          = 'Washi — Markdown Notes'
}
