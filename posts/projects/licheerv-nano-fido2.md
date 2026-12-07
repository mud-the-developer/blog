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
description: Experimental Go USB FIDO2/CTAP2 authenticator running on a RISC-V LicheeRV Nano via Linux HID gadget, with physical USER-button approval and explicit security boundaries.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/licheerv-nano-fido2-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/licheerv-nano-fido2.png?v=1" width="1280" height="720" alt="Three separate physical USER-button presses: one for registration and one for each assertion. The host verified assertion counter 1, then counter 2 after the authenticator process restarted." decoding="async"></picture>
  <figcaption>Sequence from the <a href="https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#physical-user-test-on-2026-10-15">October 15, 2026 physical USB test</a>.</figcaption>
</figure>

## Overview

The Go authenticator runs on an SG2002 RISC-V (`C906`) LicheeRV Nano with Buildroot Linux 5.10. Linux’s USB HID gadget carries FIDO2/CTAP2 requests.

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

The Windows USB host independently verified the packed attestation and both signed assertions. A disposable FIDO PIN verified the user; a separate on-board **USER** press proved presence for each operation. After restarting, the process loaded the same credential from a disposable SD vault that held no owner credentials.

The separate [operator-provided Token2 screenshot](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#operator-reported-token2-browser-test) shows browser registration and login success. It does not identify the browser, version or authenticator, and it is not the independent USB verifier run shown in the film.

> This is an experimental authenticator, not a FIDO-certified key. The process restart was not a power cycle; cold boot, power loss and production security remain outside the demonstrated scope.

## Links

- [GitHub Repository & Operator Documentation](https://github.com/mud-the-developer/licheerv-nano-fido2)
