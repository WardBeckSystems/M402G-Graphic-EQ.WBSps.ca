# MIDI 2.0 profile: Graphic-EQ.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m402g/g1` | number |
| `racks/m402g/g10` | number |
| `racks/m402g/g11` | number |
| `racks/m402g/g12` | number |
| `racks/m402g/g13` | number |
| `racks/m402g/g14` | number |
| `racks/m402g/g15` | number |
| `racks/m402g/g16` | number |
| `racks/m402g/g17` | number |
| `racks/m402g/g18` | number |
| `racks/m402g/g19` | number |
| `racks/m402g/g2` | number |
| `racks/m402g/g20` | number |
| `racks/m402g/g21` | number |
| `racks/m402g/g22` | number |
| `racks/m402g/g23` | number |
| `racks/m402g/g24` | number |
| `racks/m402g/g25` | number |
| `racks/m402g/g26` | number |
| `racks/m402g/g27` | number |
| `racks/m402g/g28` | number |
| `racks/m402g/g29` | number |
| `racks/m402g/g3` | number |
| `racks/m402g/g30` | number |
| `racks/m402g/g31` | number |
| `racks/m402g/g4` | number |
| `racks/m402g/g5` | number |
| `racks/m402g/g6` | number |
| `racks/m402g/g7` | number |
| `racks/m402g/g8` | number |
| `racks/m402g/g9` | number |
| `racks/m402g/insert` | bool |
| `racks/m402g/on` | bool |
| `racks/m402g/out_db` | number |
| `racks/m402g/out_drive` | number |
| `racks/m402g/pre_drive` | number |
| `racks/m402g/pre_gain_db` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
