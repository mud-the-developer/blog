---
title: LicheeRV Nano FIDO2 — Experimental USB Authenticator
slug: licheerv-nano-fido2
date: 2026-10-15
period: Oct. 2026
role: Creator · Embedded Systems & Security Experiment
category: project
status: active
featured: false
themes: [systems]
stack: [Go, RISC-V, Linux USB HID Gadget, FIDO2 / CTAP2, Buildroot]
repo: https://github.com/mud-the-developer/licheerv-nano-fido2
demo_url: https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md
demo_label: Read USB test evidence
tags: [project, oss, go, embedded, security, fido2]
description: A Linux board acts as the USB security key. Follow three physical approvals and see what a Windows verifier could establish after the service restarted.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/licheerv-nano-fido2-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/licheerv-nano-fido2.png?v=1" width="1280" height="720" alt="Three separate physical USER-button presses: one for registration and one for each assertion. The host verified assertion counter 1, then counter 2 after the authenticator process restarted." decoding="async"></picture>
  <figcaption>Sequence from the <a href="https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#physical-user-test-on-2026-10-15">October 15, 2026 physical USB test</a>.</figcaption>
</figure>
<div>

## Overview

I turned a small [LicheeRV Nano](https://wiki.sipeed.com/hardware/en/lichee/RV_Nano/1_intro.html) into the USB security key itself. The computer sends a sign-in request to the board. A press on its built-in **USER** button confirms that someone is there. There’s no second key or extra switch.

My question was whether the same test credential would still work after the program restarted. The computer had to verify the new response independently. A success message on the board wouldn’t be enough.

</div>
</div>

<figure class="v3-demo-figure">
  <noscript data-project-demo="licheerv-nano-fido2" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/licheerv-nano-fido2-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/licheerv-nano-fido2-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/licheerv-nano-fido2-dark.mp4?cut=5">
      <source src="/assets/media/licheerv-nano-fido2.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>The film illustrates the USB verifier run. The Windows dialog was only a cue to press the button on the Nano.</figcaption>
</figure>

## What the physical test established

The [Go program](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/README.md) runs under Buildroot Linux on the Nano’s RISC-V processor. Linux presents the board to the computer as a USB device that speaks the FIDO2 authenticator protocol. **USER/BOOT** is the presence button, not **RESET**.

Windows checked the registration evidence and both signed responses. A disposable PIN verified the test user. A separate button press confirmed physical presence for each of the three operations. The response counter went from **1 to 2** across the service restart. The vault on the memory card contained only test data.

The separate [operator-provided Token2 screenshot](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#operator-reported-token2-browser-test) shows browser registration and login success. It does not identify the browser, version or authenticator, and it is not the independent USB verifier run shown in the film.

## Between sign-ins

The [operator dashboard](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/USER-GUIDE.md) shows the vault, service and USB connection separately. Closing the menu leaves the service running. **Lock/Stop** stops it and keeps the encrypted state on the card. After a loss of power the operator has to unlock the vault again.

> The recorded restart was a process restart, not a power cycle. [Encrypted storage](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/SECURITY.md) does not make this a tamper-resistant or FIDO-certified key. The run establishes neither cold-boot reliability nor broad browser support. I would not use this prototype as my only sign-in method.

## Links

- [GitHub Repository & Operator Documentation](https://github.com/mud-the-developer/licheerv-nano-fido2)
