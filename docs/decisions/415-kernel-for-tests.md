# 415: The LGPL geometry kernel below build123d, for tests only

**Status: decided by the owner** on 2026-12-31. The answer came to the job that wrote this file with its brief, not as a comment of the owner; the job [noted it on #415](https://github.com/mkinney/pdf2sc/issues/415#issuecomment-8261444528), below [the question](https://github.com/mkinney/pdf2sc/issues/415#issuecomment-8254324255).

**What was asked.** The second maker of drawings (`tools/roundtrip/step_*.py`) uses build123d, which is Apache-2.0. The geometry kernel that comes with it, Open CASCADE, is LGPL-2.1 with an exception. [AGENTS.md](../../AGENTS.md) lets LGPL tools run as external programs in tests only, and these test programs import the kernel into their own process.

**What was decided.** Yes to this library with its kernel, for tests only. Nothing of it is in this repository, nor in what people install.

**What follows from it**

- Only `tools/roundtrip/step_*.py` and their tests import it. The plugin, the reader and the page do not.
- The job [step-sheets.yml](../../.github/workflows/step-sheets.yml) installs it from the Python package index into a folder of its own that ends with the job. It packs and uploads nothing.
- Nobody reads, copies or vendors source code of the kernel.
- It is a yes to this one library. The rule in AGENTS.md stays as it is, and another library with such a licence is a new question.

**What was dropped:** a maker of drawings without a kernel. Seen and hidden lines of any STEP file, its volume and its round faces would all have to be written anew, only for a test.
