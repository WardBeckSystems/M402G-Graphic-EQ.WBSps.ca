# Block diagrams: Graphic-EQ.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M402G Graphic Equalizer

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M402G__input(["RECEIVER"])
    M402G__rack{{"RACK ON"}}
    M402G__pre[/"PRE GAIN AND DRIVE"\]
    M402G__faders[["31 FADERS"]]
    M402G__solve[["GAIN SOLVER"]]
    M402G__in{{"IN"}}
    M402G__bells["31 SOLVED BELLS"]
    M402G__post[/"DRIVE OUT AND TRIM"\]
    M402G__output(["FILTERED FLOW"])
    M402G__input --> M402G__rack
    M402G__rack --> M402G__pre
    M402G__pre --> M402G__in
    M402G__in --> M402G__bells
    M402G__bells --> M402G__post
    M402G__post --> M402G__output
    M402G__rack --> M402G__output
    M402G__in --> M402G__post
    M402G__faders -.-> M402G__solve
    M402G__solve -.-> M402G__bells
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m402g/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m402g/pre_gain_db` `racks/m402g/pre_drive` |
| 31 FADERS | control | +/-12 dB at ISO third-octave centres 20 Hz to 20 kHz | `racks/m402g/g1` `racks/m402g/g2` `racks/m402g/g3` `racks/m402g/g4` `racks/m402g/g5` `racks/m402g/g6` `racks/m402g/g7` `racks/m402g/g8` `racks/m402g/g9` `racks/m402g/g10` `racks/m402g/g11` `racks/m402g/g12` `racks/m402g/g13` `racks/m402g/g14` `racks/m402g/g15` `racks/m402g/g16` `racks/m402g/g17` `racks/m402g/g18` `racks/m402g/g19` `racks/m402g/g20` `racks/m402g/g21` `racks/m402g/g22` `racks/m402g/g23` `racks/m402g/g24` `racks/m402g/g25` `racks/m402g/g26` `racks/m402g/g27` `racks/m402g/g28` `racks/m402g/g29` `racks/m402g/g30` `racks/m402g/g31` |
| GAIN SOLVER | control | Newton steps (8) on the interaction matrix until each centre reads its fader; bell gains up to +/-36 dB | – |
| IN | switch | IN out: straight through | `racks/m402g/insert` |
| 31 SOLVED BELLS | filter | Cascade of bells, Q 2.5, cuts as inverted boosts; bands above 0.49 x rate left out | – |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m402g/out_drive` `racks/m402g/out_db` |
| FILTERED FLOW | output | The output flow of the module | – |
