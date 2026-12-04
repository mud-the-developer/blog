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

## Overview

**LicheeRV Nano FIDO2** turns an SG2002 RISC-V (`C906`) LicheeRV Nano running Buildroot Linux 5.10 into an experimental USB FIDO2/CTAP2 authenticator bridged to Linux's USB HID gadget subsystem.

<figure class="v3-demo-figure">
  <noscript data-project-demo="licheerv-nano-fido2" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/licheerv-nano-fido2-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/licheerv-nano-fido2-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/licheerv-nano-fido2-dark.mp4?cut=5">
      <source src="/assets/media/licheerv-nano-fido2.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>The film illustrates a physical USB test. A disposable FIDO PIN verified the user; pressing the on-board USER button established physical presence. The three presses approved registration, authentication and a second authentication after the process restarted. The host verified both assertions; the signature counter advanced from 1 to 2.</figcaption>
</figure>

## What the physical test established

In the [October 15 physical USER test](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#physical-user-test-on-2026-10-15), a Windows USB test host sent CTAP requests to the Nano and independently verified the replies. The Windows dialog only indicated when to press; the approval was the **physical USER button** on the board. The test used a disposable SD vault, not an owner's account or credentials.

| Operation | What the test verified |
| --- | --- |
| Register, then press USER | The authenticator created a credential; the host verified the packed attestation. |
| Authenticate, then press USER again | The host verified the signed assertion and read counter **1**. |
| Restart the authenticator process, authenticate and press USER | The same credential loaded from SD, the host verified the new assertion, and the counter reached **2**. |

The separate [operator-provided Token2 screenshot](https://github.com/mud-the-developer/licheerv-nano-fido2/blob/3c7d659edfd724f9bb6ad72ad309226e4ea6edce/docs/TEST-STATUS.md#operator-reported-token2-browser-test) shows browser registration and login success. It does not identify the browser, version or authenticator, and it is not the independent USB verifier run shown in the film.

> This is an experimental authenticator, not a FIDO-certified key. The process restart was not a power cycle; cold boot, power loss and production security remain outside the demonstrated scope.

## Links

- [GitHub Repository & Operator Documentation](https://github.com/mud-the-developer/licheerv-nano-fido2)
