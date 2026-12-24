# OpenCADStudio - Unreleased (2026-12-23 to Present)

> **Summary:** The web bundle and the Android app of a release build again.

## This fork

### 🧭 Release packaging

v2026.53.6 could not build its web bundle or its Android app; the Linux and Windows packages were not affected. The merge of upstream had left the web build's hook with two names for one directory, and the right-click PDF converter's error box asked Android's stand-in for `rfd` for a message box it does not have. Both build again. Nothing changes in the application.
