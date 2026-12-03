<h1 align="center">O And O Safeerase Pro 19 - Secure Data Erasure Utility on Windows 10/11</h1>

<p align="center"><i>O And O Safeerase Pro 19 is a Windows utility for permanently erasing drives, shredding individual files, and cleaning leftover free space so deleted data cannot be recovered. It is used by IT technicians, privacy-conscious professionals, and anyone preparing a machine for resale, donation, or disposal.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="O And O Safeerase Pro 19 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://santiagosimmons.github.io/o-and-o-safeerase-pro-19/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About O And O Safeerase Pro 19

O And O Safeerase Pro 19 is a data erasure program from O And O that overwrites storage media at the sector level rather than relying on the delete and format commands built into Windows. Unlike a simple file deletion, which only removes the pointer to the data, this program writes patterns over the actual bytes on disk so the original content is gone. Unlike drive manufacturers' tools, it works across brands and covers hard drives, solid-state drives, and removable media in one interface.

The program was built for the practical side of IT asset disposal and privacy compliance, where a machine has to change hands and the previous owner's data must not travel with it. On Windows 10 and 11 it handles whole-drive wipes, individual file shredding, free space cleaning on drives that stay in service, and scheduled erase jobs that run unattended. It sits alongside backup and imaging tools rather than replacing them, and it is typically the last thing run on a machine before it leaves the building.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | Not required for local erase jobs | Internet access for updates and license activation |
| Storage | 150 MB for installation | 500 MB free on the system drive |
| Target media | One attached drive or removable device | Multiple drives attached for batch wipe jobs |

## What It Does

* Overwrites entire hard drives, solid-state drives, and USB media with selectable pass patterns until the original content is unrecoverable.
* Shreds individual files and folders on demand, including files too large to send to the Recycle Bin.
* Cleans free space on drives that remain in service so previously deleted files cannot be carved out by recovery tools.
* Schedules erase jobs to run at a set date and time, including unattended wipes after business hours.
* Produces a post-erase report recording the device, method used, timestamps, and verification result.
* Verifies the wipe by sampling sectors and confirming that no readable data remains.
* Manages a queue of multiple drives or file sets so a batch of machines can be processed in sequence.

## Why It's Useful

Formatting a drive feels final, but it usually is not. Windows leaves the data in place and only rewrites the file table, which means a recovery utility can often pull documents, photos, and account details back off a drive that was "wiped" the ordinary way. O And O Safeerase Pro 19 closes that gap by writing over the actual storage, so a laptop headed to a buyer or a charity does not carry the previous owner's tax returns with it.

The free space cleaning mode solves a quieter problem. On a work machine that stays in service, deleted files linger in unallocated space for months, and anyone with the right tool can recover them. Running a free space clean on a schedule removes that residue without touching the files the user still needs.

Scheduled erase tasks matter when machines leave in batches. Instead of remembering to wipe each drive by hand, a technician can queue the job and let it run overnight, then collect the reports the next morning as a record for compliance. The verification step is what turns the job into something an auditor will accept.

## Getting Started

1. Run the installer and complete setup, then launch O And O Safeerase Pro 19 from the Start menu.
2. Open Settings > Erase Method and choose a pass pattern; the default multi-pass option is appropriate for most disposal work.
3. Connect or select the drive you intend to erase and confirm it appears in the device list with the correct capacity and label.
4. Choose Wipe Drive for full media erasure, or Shred Files if you only need to remove specific documents.
5. Start the job and wait for the progress indicator to reach completion; do not disconnect the drive while it runs.
6. Open the report saved at the end of the job and confirm the verification result reads as passed before releasing the machine.

## Common Tasks

**Wipe a laptop before resale.** Connect the drive through a USB adapter, select it in the device list, choose Wipe Drive, pick the pass pattern, and press Start. The job runs to completion and writes a report you can keep with the asset record.

**Shred a folder of old contracts.** Choose Shred Files, add the folder, confirm the file count in the summary panel, and start the job. The files are overwritten in place rather than moved to the Recycle Bin.

**Clean free space on a working PC.** Select the system drive, choose Clean Free Space, and let it run during a lunch break. Only unallocated space is touched, so installed programs and user files are unaffected.

**Schedule a wipe for after hours.** Add the drive to the queue, open the Schedule tab, set the date and time, and save the task. The machine can be locked and left; the job runs unattended and logs the result.

## FAQ

### Does O And O Safeerase Pro 19 work on solid-state drives?

Yes. The program detects the drive type and adjusts its overwrite routine for SSDs, including drives connected through USB enclosures, so the erase covers the full addressable capacity of the device.

### Can I erase a drive that is currently the system drive?

Not while Windows is running from it. To wipe the system drive, create the bootable erase environment from the Tools menu and start the machine from that media, then select the internal drive from the list.

### Where are the erase reports stored?

Reports are written to the location set under Settings > Reports, which defaults to a folder in your Documents. Each report is a separate file named with the device serial and the job timestamp.

### What happens if a job is interrupted by a power loss?

The job is marked incomplete in the log, and the drive should be treated as partially erased. Re-run the same wipe on that drive before releasing it; the program will restart the overwrite from the beginning.

## Notes

O And O Safeerase Pro 19 is a product of O And O. Windows is a trademark of Microsoft Corporation. Drive models, firmware behavior, and erase timing vary by hardware, so confirm results against the verification report before disposing of any device.