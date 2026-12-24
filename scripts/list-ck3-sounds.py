"""List CK3 FMOD events and snapshots using Windows x64 Python 3.9+.

py -3 scripts/list-ck3-sounds.py "E:/SteamLibrary/steamapps/common/Crusader Kings III"
Pass --check to compare with the Rust table. Use only a trusted game installation.
"""

import argparse
import ctypes as ct
import json
import os
from pathlib import Path
import re

FMOD_VERSION = 0x00020211  # FMOD 2.02.11 shipped with CK3 1.21.2
FMOD_OUTPUTTYPE_NOSOUND = 2
FMOD_STUDIO_INIT_SYNCHRONOUS_UPDATE = 4


def read_paths(root):
    binaries = root / "binaries"
    banks = root / "game/sound/banks"
    with os.add_dll_directory(str(binaries)):
        core = ct.CDLL(str(binaries / "fmod.dll"))
        studio = ct.CDLL(str(binaries / "fmodstudio.dll"))

    def check(fn, *args):
        result = fn(*args)
        if result:
            raise RuntimeError(f"{fn.__name__} returned FMOD_RESULT {result}")

    system = ct.c_void_p()
    check(studio.FMOD_Studio_System_Create, ct.byref(system), FMOD_VERSION)
    try:
        audio = ct.c_void_p()
        check(studio.FMOD_Studio_System_GetCoreSystem, system, ct.byref(audio))
        check(core.FMOD_System_SetOutput, audio, FMOD_OUTPUTTYPE_NOSOUND)
        check(studio.FMOD_Studio_System_Initialize, system, 32,
              FMOD_STUDIO_INIT_SYNCHRONOUS_UPDATE, 0, None)

        def load(file):
            bank = ct.c_void_p()
            check(studio.FMOD_Studio_System_LoadBankFile, system,
                  str(file).encode("utf-8"), 0, ct.byref(bank))
            return bank

        master = banks / "Master Bank.bank"
        index = banks / "Master Bank.strings.bank"
        strings = load(index)
        count = ct.c_int()
        buf = ct.create_string_buffer(4096)
        check(studio.FMOD_Studio_Bank_GetStringCount, strings, ct.byref(count))
        paths = []
        for i in range(count.value):
            check(studio.FMOD_Studio_Bank_GetStringInfo, strings, i, None, buf, len(buf), None)
            path = buf.value.decode("utf-8")
            if path.startswith(("event:/", "snapshot:/")):
                paths.append(path)
        if not paths or len(set(p.lower() for p in paths)) != len(paths):
            raise ValueError("Empty or ambiguous FMOD registry")

        # The global index also includes DLC banks absent from a given installation.
        # Check coverage of installed banks without dropping those additional paths.
        for file in [master, *sorted(set(banks.glob("*.bank")) - {master, index})]:
            bank = load(file)
            check(studio.FMOD_Studio_Bank_GetEventCount, bank, ct.byref(count))
            if not count.value:
                continue
            events = (ct.c_void_p * count.value)()
            check(studio.FMOD_Studio_Bank_GetEventList, bank, events, len(events), ct.byref(count))
            for ptr in events:
                check(studio.FMOD_Studio_EventDescription_GetPath, ct.c_void_p(ptr),
                      buf, len(buf), None)
                if buf.value.decode("utf-8") not in paths:
                    raise ValueError(f"Unindexed event in {file}: {buf.value!r}")
        return sorted(paths)
    finally:
        check(studio.FMOD_Studio_System_Release, system)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("install", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    paths = read_paths(args.install.resolve(strict=True))
    if args.check:
        table = Path(__file__).resolve().parents[1] / "src/ck3/tables/sounds.rs"
        rows = re.findall(r'^    "(.+)",$', table.read_text(encoding="utf-8"), re.M)
        if rows != paths:
            raise SystemExit(f"Registry differs from {table}. Run without --check to list paths.")
        print(f"Matched {len(paths)} paths.")
    else:
        for path in paths:
            print(f"    {json.dumps(path, ensure_ascii=False)},")
