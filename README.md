<h1 align="center">Hopper Disassembler - Binary Analysis and Reverse Engineering Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Hopper Disassembler - disassembler, binary analysis, reverse engineering, x86, ARM</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hopper Disassembler on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Install in One Click</h2>

<p align="center">
  <a href="https://craftkernelsouth.github.io/hopper-disassembler/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Hopper Disassembler
​
Hopper Disassembler is a reverse engineering application from Cryptic Apps that loads compiled executables and object files, then produces annotated assembly listings, call graphs, and pseudo-code views for debugging, malware triage, and security research.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 4 GB | 16 GB |
| GPU | DirectX 10 capable | DirectX 11 capable |
| Storage | 500 MB free | 2 GB free |
| Analysis scope | Single 32-bit binary | Large 64-bit binaries and shared libraries |

## Recipes

### Recipe 1: Load and disassemble a PE executable

Get an annotated listing for a Windows program you need to inspect.

1. Click **File > Open** and select a `.exe` or `.dll` file.
2. In the loader dialog, confirm the architecture Hopper detects.
3. Wait for analysis to finish, then browse the **Labels** pane for functions.
4. Press **Space** on a symbol to jump to its disassembly.

**Gotcha:** Stripped PEs will show generic `sub_XXXX` names, so start from the entry point or imports instead of labels.

### Recipe 2: Set a breakpoint on a function and inspect registers

Trace runtime behavior of a routine inside the debugger.

1. Open the binary and double-click the target function to focus it.
2. Right-click the first instruction and choose **Set Breakpoint**.
3. Click **Run** and supply any required arguments.
4. When the breakpoint hits, read the **Registers** and **Stack** panes.

**Gotcha:** Breakpoints on ASLR-enabled images shift per run, so prefer breakpoints placed after the module base is resolved.

### Recipe 3: Rename symbols and add comments to a listing

Document your findings so the next session picks up where you left off.

1. Select a function or address in the disassembly view.
2. Press **N** and type a descriptive name, then confirm.
3. Place the cursor on an instruction and press **;** to add a comment.
4. Save your work with **File > Save As** using the `.hop` document format.

**Gotcha:** Comments attach to raw addresses, so re-analyzing a different build of the binary will drop most of them.

### Recipe 4: Locate string references to find a message handler

Jump from a UI string to the code that consumes it.

1. Open the **Strings** pane and filter for a message fragment.
2. Double-click the string to reach its address.
3. Press **X** to list cross-references to that address.
4. Click a reference to land on the calling routine.

**Gotcha:** Wide-character strings appear under a separate encoding entry, so check UTF-16 results if narrow search fails.

### Recipe 5: Generate a call graph for a suspicious module

Map which routines reach a sensitive API.

1. Select the entry function or an import stub in the **Labels** pane.
2. Open **View > Call Graph** to render the relationship view.
3. Fit the graph and click nodes to navigate between callers and callees.
4. Export the graph image for a report.

**Gotcha:** Indirect calls through register or pointer operands produce no edges, so the graph understates real reachability.

### Recipe 6: Export a modified listing as assembly source

Produce a text listing someone else can read.

1. Open **File > Export** and choose the assembly output format.
2. Set the output path and confirm the target syntax options.
3. Enable symbol and comment inclusion so annotations carry over.
4. Click **Export** and open the result in a text editor to verify formatting.

**Gotcha:** Exported listings are not reassemblable source, so treat them as documentation rather than build input.

## FAQ

### Does Hopper Disassembler read Mach-O and ELF files on Windows?

Yes. The loader supports PE, ELF, and Mach-O binaries, so you can inspect cross-platform modules from a Windows host.

### Can I extend Hopper with custom scripts?
​
Hopper exposes a scripting interface for automating analysis, and you can bind a Python interpreter to run scripts against the loaded document.

### What file type keeps my annotations between sessions?

Save the document as a `.hop` file. The native document retains names, comments, and navigation state for that specific binary.

### Does the disassembler support 64-bit ARM binaries?

Yes, the ARM64 loader handles 64-bit ARM executables and libraries alongside x86 and x86-64 targets.

## Notes

Hopper Disassembler is developed by Cryptic Apps. Windows, Mach-O, ELF, and PE are referenced only to describe supported formats and platforms, and all trademarks remain the property of their respective owners.

<!-- m:d85b1aa889 -->
