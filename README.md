<h1 align="center">Winhex Forensic X Ways 20 - Disk Forensics and Hex Editing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=161b22" alt="Version 2026.1"></p>
​
<p align="center"><i>Winhex Forensic X Ways 20 - disk forensics, hex editor, raw sector inspection, file carving, template parsing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Winhex Forensic X Ways 20 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 One-Click Setup</h2>
​
<p align="center">
  <a href="https://nileshh3.github.io/winhex-forensic-x-ways-20/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A digital forensics examiner with a small consultancy, twelve years in the trade and four on Winhex Forensic X Ways 20. Most weeks involve pulled drives, seized laptops, and the odd memory card, imaging them, carving deleted material, and writing findings that hold up in a report.

## Opening question

> Q: What does a normal day with Winhex Forensic X Ways 20 look like for you?

Most mornings start with mounting an image and poking through the sector view. I lean hard on the template system, applying a partition template to a volume, then a file system template underneath it, so the offsets make sense before I go hunting. The hex view does the rest.

## On the workflow

> Q: How do you start a case in Winhex Forensic X Ways 20?

I open the image as a read-only disk, take a hash first so the chain of custody is clean, then clone it to a working copy. From there I map partitions with the template manager. Getting the partition table right up front saves hours of staring at misaligned offsets later.

> Q: What does the middle of a session usually involve?

Carving. I run a raw search for file signatures across unallocated space, then verify hits by opening the recovered files in the internal viewer. Position manager bookmarks keep my spots. When a signature match looks suspicious, a quick custom template tells me whether the header fields are consistent.

> Q: How do you wrap up and hand things off?

I export carved files to a case folder with original offsets kept in the filename, then write up findings. The block-level reports and hash reports get PDF'd straight from the tool. Reviewers get the image hash and my position manager bookmarks as a trail they can follow.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Automation | check the carve results by hand every time |
| Templates | worth building early |
| Hex view | the whole point |
| Signatures | best kept narrow |
| Chain of custody | hashing first is non-negotiable |

## Closing question

> Q: What would you tell someone starting with Winhex Forensic X Ways 20 today?

Set the read-only flag on everything before you touch it, and save a fresh backup image before your first carve. Build one custom template for the format you see most, because once offsets mean something, the sector view stops being a wall of bytes.

## Notes
​
Winhex Forensic X Ways 20 is a product of X-Ways Software Technology AG. Windows is a trademark of Microsoft Corporation. This interview reflects one examiner's habits, not vendor guidance.

<!-- m:d2030bb150 -->
