# Report

Lumo did quite well on the default settings as of 09-17-2025

## Process

I followed the instructions it told me exactly and copy and pasted the error message I received. I then copy and pasted the new fixed src/main.rs it generated automatically.

## Results

I haven't looked at the code, but the codebase is concise and the tone is good.

Luno seems capable of delivering good code w/o the headaches of someo of the larger AI companies. It being fast, private, and free, and that all SOTM models eventually devolve into spaghetti code and hallucinations anyways, this seems like about the right level of useful coding assistant w/o crazy cost, time, and poor TOS as the frontier AI companies. I might even prefer it. It feels like Gemini or Grok or GPT5 or whatever can be slow and give long and incorrect explanations that might be on some benchmark better, but I'd rather something that fails quick and in simple ways, not in complicated ways perhaps. I should test more. This is a vibes review, not a sciencey one.

## Additional Note

I tried a version manually copying the code and a version using Claude Code and instructing it to follow the instructions exactly and not change any code. Despite this, Claude Code fixed the one error, and nothing else (changing "use fm_synth::fm_synthesize;" to "use crate::fm_synthesize;").

Although technically not following the instructions I gave it, this is exactly the kind of behavior that would be useful in a system where one LLM tool is being used to interpret another. So Lumo interpreted by Claude Code is a potentially based combo, if Lumo's general code styling and organization is preferable.

In fact, this system of asking Claude Code to follow the exact instructions from another LLM who's code style is preffered (if more prone to simple mistakes) may be quite a good system for some...
