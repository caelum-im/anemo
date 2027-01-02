#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.
"""Checks that a program for iOS starts on the oldest iOS it is for.

    scripts/check-ios-symbols.py PROGRAM MINIMUM   # as in "anemo-ios 12.0"

iOS ends a program at its start if a function, a constant or a framework it
was linked with is missing. Linking tells nothing of that, as it is done
against the newest iOS. So this has Clang look up each of them in Apple's
headers, which say since when they are there. What the headers don't have is
in UNDECLARED, by hand.

Classes and methods are looked up as they are used, and may be newer where
the code asks for the version first, with `available!`.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

# The frameworks that iOS 12 has, of those in HEADERS and what they bring in.
LIBRARIES = """
    AVFoundation AudioToolbox CFNetwork CoreAudio CoreFoundation CoreGraphics
    CoreMedia CoreText CoreVideo Foundation ImageIO Metal QuartzCore
    SafariServices Security UIKit UserNotifications VideoToolbox
    libSystem.B libobjc.A libc++.1 libiconv.2
""".split()

HEADERS = """
    AVFoundation/AVFoundation.h AudioToolbox/AudioToolbox.h CoreAudio/CoreAudioTypes.h
    CoreFoundation/CoreFoundation.h CoreGraphics/CoreGraphics.h CoreMedia/CoreMedia.h
    CoreText/CoreText.h CoreVideo/CoreVideo.h Foundation/Foundation.h Metal/Metal.h
    QuartzCore/QuartzCore.h SafariServices/SafariServices.h Security/Security.h
    Security/SecureTransport.h UIKit/UIKit.h UserNotifications/UserNotifications.h
    VideoToolbox/VideoToolbox.h
    Block.h CommonCrypto/CommonCrypto.h CommonCrypto/CommonRandom.h TargetConditionals.h
    aio.h arpa/inet.h copyfile.h crt_externs.h ctype.h dirent.h dispatch/dispatch.h
    dlfcn.h errno.h execinfo.h fcntl.h fenv.h grp.h iconv.h ifaddrs.h langinfo.h
    libkern/OSCacheControl.h libproc.h locale.h mach-o/dyld.h mach/mach.h mach/mach_time.h
    mach/semaphore.h mach/thread_policy.h malloc/malloc.h math.h net/if.h netdb.h
    netinet/in.h objc/message.h objc/runtime.h objc/objc-exception.h objc/objc-sync.h
    os/lock.h os/log.h os/signpost.h poll.h pthread.h pthread/qos.h pwd.h removefile.h
    sched.h semaphore.h setjmp.h signal.h spawn.h stdio.h stdlib.h string.h sys/acl.h
    sys/attr.h sys/clonefile.h sys/event.h sys/file.h sys/ioctl.h sys/mman.h sys/mount.h
    sys/param.h sys/random.h sys/resource.h sys/select.h sys/sem.h sys/shm.h sys/socket.h
    sys/stat.h sys/statvfs.h sys/sysctl.h sys/time.h sys/times.h sys/types.h sys/uio.h
    sys/utsname.h sys/wait.h sys/xattr.h syslog.h termios.h time.h unistd.h unwind.h
    util.h utime.h utmpx.h uuid/uuid.h wchar.h wctype.h xlocale.h
""".split()

# What compilers call, and no header declares. All of it is older than iOS 12:
# the checks of buffers and stacks, unwinding, counting references (since
# iOS 5; _objc_alloc since iOS 7), and how the program finds its functions.
UNDECLARED = set("""
    ___bzero ___cxa_atexit ___memcpy_chk ___memmove_chk ___memset_chk
    ___snprintf_chk ___sprintf_chk ___stack_chk_fail ___stack_chk_guard
    ___strcat_chk ___strcpy_chk ___strlcat_chk ___strlcpy_chk ___strncat_chk
    ___strncpy_chk ___vsnprintf_chk
    __Unwind_GetDataRelBase __Unwind_GetTextRelBase
    _objc_alloc _objc_autorelease _objc_autoreleasePoolPop
    _objc_autoreleasePoolPush _objc_autoreleaseReturnValue _objc_copyWeak
    _objc_destroyWeak _objc_initWeak _objc_loadWeakRetained _objc_moveWeak
    _objc_release _objc_retain _objc_retainAutorelease
    _objc_retainAutoreleaseReturnValue _objc_retainAutoreleasedReturnValue
    _objc_retainBlock _objc_storeStrong _objc_storeWeak
    dyld_stub_binder
""".split())

IMPORT = re.compile(r"\(undefined[^)]*\) (weak )?external (?:\[[^]]*\] )?(\S+) \(from ([^)]+)\)")
CLASS = re.compile(r"_OBJC_(?:META)?CLASS_\$_(\w+)")


def run(*command, **options):
    return subprocess.run(command, text=True, capture_output=True, **options)


def output(*command):
    done = run(*command)
    if done.returncode != 0:
        sys.exit(f"{' '.join(command)}: {done.stderr}")
    return done.stdout


def libraries(program):
    """The names of the libraries that it can't start without."""
    found = []
    commands = output("xcrun", "otool", "-l", program).split("Load command ")
    for command in commands:
        # Not LC_LOAD_WEAK_DYLIB, which may be missing.
        if re.search(r"\bcmd LC_(LOAD|REEXPORT)_DYLIB\b", command):
            found.append(re.search(r"\bname (\S+)", command)[1])
    return found


def compiles(sdk, headers, body, minimum, folder):
    """What Clang says of a function with that body, one line each."""
    source = folder / "check.m"
    includes = "".join(f"#import <{header}>\n" for header in headers)
    source.write_text(f"{includes}\n#undef errno\nvoid check(void);\nvoid check(void) {{\n{body}}}\n")
    done = run(
        "xcrun", "clang", "-fsyntax-only", "-ferror-limit=0", "-Wno-everything",
        "-Werror=unguarded-availability", "-Werror=unguarded-availability-new",
        "-fno-builtin", "-fno-caret-diagnostics", "-target", f"arm64-apple-ios{minimum}",
        "-isysroot", sdk, str(source),
    )  # fmt: skip
    errors = [line for line in done.stderr.splitlines() if "error:" in line]
    if done.returncode != 0 and not errors:
        sys.exit(f"clang ended with {done.returncode}: {done.stderr}")
    return errors


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    program, minimum = sys.argv[1:]
    problems = []

    oldest = re.search(r"\bminos (\S+)", output("xcrun", "vtool", "-show-build", program))
    if not oldest or oldest[1] != minimum:
        problems.append(f"it is for iOS {oldest and oldest[1]}, not {minimum}")
    for library in libraries(program):
        name = Path(library).name.removesuffix(".dylib")
        if name not in LIBRARIES:
            problems.append(f"{library} is not known to be in iOS {minimum}")

    sdk = output("xcrun", "--sdk", "iphoneos", "--show-sdk-path").strip()
    headers = [
        header
        for header in HEADERS
        if (Path(sdk) / "usr/include" / header).exists()
        or (
            Path(sdk)
            / "System/Library/Frameworks"
            / f"{header.split('/')[0]}.framework/Headers"
            / header.split("/")[-1]
        ).exists()
    ]
    symbols = {
        symbol: library
        for weak, symbol, library in IMPORT.findall(output("xcrun", "nm", "-mu", program))
        if not weak
    }
    if not symbols:
        problems.append("it imports nothing, which can't be")
    with tempfile.TemporaryDirectory() as folder:
        broken = compiles(sdk, headers, "", minimum, Path(folder))
        if broken:
            sys.exit("the headers do not compile:\n" + "\n".join(broken))
        names = {}
        for symbol in symbols:
            found = CLASS.fullmatch(symbol)
            name = found[1] if found else symbol.removeprefix("_")
            # Where the C library has several of one function, the others
            # have a suffix, as in _fopen$DARWIN_EXTSN.
            names[name.split("$")[0]] = (symbol, bool(found))
        body = [
            f"(void)[{name} class];\n" if is_class else f"(void)&{name};\n"
            for name, (_, is_class) in names.items()
        ]
        said = compiles(sdk, headers, "".join(body), minimum, Path(folder))
    unknown = set()
    for line in said:
        if quoted := re.search(r"'(\w+)' is only available", line):
            symbol = names.get(quoted[1], (quoted[1],))[0]
            problems.append(f"{symbol}: {line.split('error: ')[1]}")
        elif quoted := re.search(r"undeclared identifier '(\w+)'|'(\w+)' is unavailable", line):
            name = quoted[1] or quoted[2]
            unknown.add(names.get(name, (name,))[0])
        else:
            problems.append(line)
    for symbol in sorted(unknown - UNDECLARED):
        problems.append(f"{symbol}, from {symbols.get(symbol)}, is in no header for iOS")

    if problems:
        print(f"{program} may not start on iOS {minimum}:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        sys.exit(1)
    print(f"{program} needs nothing newer than iOS {minimum} ({len(symbols)} symbols)")


if __name__ == "__main__":
    main()
