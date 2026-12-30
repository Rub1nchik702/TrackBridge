"""Safe post-build binary, UI, and release archive verification for TrackBridge (Tauri v2).

Modeled after Merno's tools/smoke.py discipline:
  - Never modifies %APPDATA%, never triggers UAC, never installs system-wide.
  - Verifies PE32+ x64 GUI binary properties, imports, embedded version & icon.
  - Runs offline --self-test (60 Rust checks) and isolated portable GUI smoke boot.
  - Verifies dist/ in headless Chrome across 1280x840 and 1020x700 (zero scroll, zero clipping, zero JS/network errors).
  - Verifies release artifacts in dist-release/ (NSIS setup.exe, portable ZIP, SHA256SUMS.txt, update.json).

Usage:
  python tools/smoke.py
  python tools/smoke.py --release-dir dist-release --expected-version 1.17.0
"""
import argparse
import base64
import ctypes
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import time
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]

# System Windows DLLs + WebView2Loader.dll allowed for TrackBridge gnullvm/msvc builds.
ALLOWED_IMPORTS = {
    "kernel32.dll",
    "advapi32.dll",
    "user32.dll",
    "shell32.dll",
    "ole32.dll",
    "oleaut32.dll",
    "ntdll.dll",
    "gdi32.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "combase.dll",
    "msimg32.dll",
    "shlwapi.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "crypt32.dll",
    "secur32.dll",
    "ws2_32.dll",
    "winmm.dll",
    "mfplat.dll",
    "mfreadwrite.dll",
    "mfuuid.dll",
    "propsys.dll",
    "uxtheme.dll",
    "dwmapi.dll",
    "imm32.dll",
    "version.dll",
    "userenv.dll",
    "netapi32.dll",
    "iphlpapi.dll",
    "dnsapi.dll",
    "winhttp.dll",
    "wininet.dll",
    "ucrtbase.dll",
    "msvcrt.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll",
    "msvcp140.dll",
    "webview2loader.dll",
    "rpcrt4.dll",
    "sechost.dll",
    "cfgmgr32.dll",
    "setupapi.dll",
    "powrprof.dll",
    "wtsapi32.dll",
    "ncrypt.dll",
    "cryptnet.dll",
    "wintrust.dll",
    "mswsock.dll",
    "schannel.dll",
    "oleacc.dll",
    "uiautomationcore.dll",
    "dwrite.dll",
    "d2d1.dll",
    "dxgi.dll",
    "d3d11.dll",
    "opengl32.dll",
    "shcore.dll",
}


def pe_info(data: bytes):
    """Return (subsystem, has_clr, imports) for a PE32+ binary."""
    assert data[:2] == b"MZ", "Not a Windows MZ executable"
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[pe : pe + 4] == b"PE\0\0", "Missing PE signature"
    optional = pe + 24
    assert struct.unpack_from("<H", data, optional)[0] == 0x20B, "Not 64-bit PE32+"
    sections_count = struct.unpack_from("<H", data, pe + 6)[0]
    optional_size = struct.unpack_from("<H", data, pe + 20)[0]
    sections = [
        struct.unpack_from("<8sIIII", data, optional + optional_size + i * 40)
        for i in range(sections_count)
    ]

    def offset(rva: int) -> int:
        for _, virtual_size, address, raw_size, raw in sections:
            if address <= rva < address + max(virtual_size, raw_size):
                return rva - address + raw
        raise ValueError(f"Unmapped RVA: {hex(rva)}")

    directories = optional + 112
    imports = []
    table = struct.unpack_from("<I", data, directories + 8)[0]
    if table:
        at = offset(table)
        while True:
            name_rva = struct.unpack_from("<IIIII", data, at)[3]
            if not name_rva:
                break
            start = offset(name_rva)
            end = data.index(b"\0", start)
            imports.append(data[start:end].decode("ascii").lower())
            at += 20
    clr = struct.unpack_from("<II", data, directories + 14 * 8) != (0, 0)
    subsystem = struct.unpack_from("<H", data, optional + 68)[0]
    return subsystem, clr, imports


def pe_file_version(exe_path: Path) -> str:
    """Read VS_FIXEDFILEINFO version from Windows PE binary via version.dll."""
    version_dll = ctypes.windll.version
    path_w = ctypes.c_wchar_p(str(exe_path))
    dummy = ctypes.c_uint32(0)
    size = version_dll.GetFileVersionInfoSizeW(path_w, ctypes.byref(dummy))
    assert size > 0, f"Missing Windows PE version resource in {exe_path}"
    buf = ctypes.create_string_buffer(size)
    ok = version_dll.GetFileVersionInfoW(path_w, 0, size, buf)
    assert ok != 0, f"GetFileVersionInfoW failed for {exe_path}"
    ptr = ctypes.c_void_p()
    length = ctypes.c_uint(0)
    ok = version_dll.VerQueryValueW(buf, ctypes.c_wchar_p("\\"), ctypes.byref(ptr), ctypes.byref(length))
    assert ok != 0 and length.value >= 52, "Missing VS_FIXEDFILEINFO"
    # dwSignature, dwStrucVersion, dwFileVersionMS, dwFileVersionLS
    _, _, ms, ls = struct.unpack("<IIII", ctypes.string_at(ptr.value, 16))
    return f"{ms >> 16}.{ms & 0xFFFF}.{ls >> 16}.{ls & 0xFFFF}"


def check_exe(exe_path: Path, expected_version: str):
    assert exe_path.is_file(), f"Missing executable: {exe_path}"
    data = exe_path.read_bytes()
    subsystem, clr, imports = pe_info(data)
    assert subsystem == 2, f"{exe_path}: expected GUI subsystem (2), got {subsystem}"
    assert not clr, f"{exe_path}: unexpected CLR (.NET) header"

    unexpected = [
        d
        for d in imports
        if d not in ALLOWED_IMPORTS and not d.startswith(("api-ms-win-", "ext-ms-win-"))
    ]
    assert not unexpected, f"{exe_path}: unexpected DLL imports: {unexpected}"

    pe_ver = pe_file_version(exe_path)
    want_prefix = f"{expected_version}."
    assert pe_ver.startswith(want_prefix), f"PE version {pe_ver} does not match {expected_version}"

    # Verify embedded Win32 icon is present via shell32 ExtractIconExW
    shell32 = ctypes.windll.shell32
    count = shell32.ExtractIconExW(str(exe_path), -1, None, None, 0)
    assert count > 0, f"No embedded icon resource found in {exe_path}"

    print(f"[PASS] PE32+ check: {exe_path.name} (GUI, PE {pe_ver}, {count} icon(s), {len(imports)} imports)")


def check_self_test_and_gui_smoke(exe_path: Path, dll_path: Path):
    with tempfile.TemporaryDirectory(prefix="tb_smoke_") as td:
        tmp = Path(td)
        test_exe = tmp / "TrackBridge.exe"
        shutil.copy2(exe_path, test_exe)
        if dll_path.is_file():
            shutil.copy2(dll_path, tmp / "WebView2Loader.dll")
        (tmp / "portable.txt").write_text("", encoding="utf-8")

        # 1. Offline --self-test (60 checks)
        res = subprocess.run([str(test_exe), "--self-test"], cwd=tmp, timeout=30)
        assert res.returncode == 0, f"--self-test exited with {res.returncode}"
        report = (tmp / "self-test.txt").read_text(encoding="utf-8").strip()
        assert report.startswith("PASS:"), f"Unexpected self-test output: {report}"
        print(f"[PASS] --self-test: {report}")

        # 2. Isolated portable GUI startup smoke test (never touches %APPDATA%)
        proc = subprocess.Popen([str(test_exe)], cwd=tmp)
        try:
            time.sleep(3.0)
            assert proc.poll() is None, f"GUI process exited prematurely with code {proc.returncode}"
            print(f"[PASS] Portable GUI smoke boot: alive (PID {proc.pid})")
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()


class MinimalCDP:
    def __init__(self, ws_url: str):
        rest = ws_url.split("ws://", 1)[1]
        hostport, path = rest.split("/", 1)
        host, port = hostport.split(":")
        self.s = socket.create_connection((host, int(port)), timeout=10)
        key = base64.b64encode(os.urandom(16)).decode()
        req = (
            f"GET /{path} HTTP/1.1\r\n"
            f"Host: {hostport}\r\n"
            f"Upgrade: websocket\r\n"
            f"Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            f"Sec-WebSocket-Version: 13\r\n\r\n"
        )
        self.s.sendall(req.encode())
        buf = b""
        while b"\r\n\r\n" not in buf:
            buf += self.s.recv(4096)
        self.buf = buf.split(b"\r\n\r\n", 1)[1]
        self.id = 0
        self.events = []

    def _recv_exact(self, n: int) -> bytes:
        while len(self.buf) < n:
            chunk = self.s.recv(65536)
            if not chunk:
                raise EOFError("CDP socket closed")
            self.buf += chunk
        res, self.buf = self.buf[:n], self.buf[n:]
        return res

    def _read_frame(self) -> str:
        _, b2 = self._recv_exact(2)
        ln = b2 & 0x7F
        if ln == 126:
            ln = struct.unpack(">H", self._recv_exact(2))[0]
        elif ln == 127:
            ln = struct.unpack(">Q", self._recv_exact(8))[0]
        return self._recv_exact(ln).decode("utf-8", "replace")

    def call(self, method: str, params=None):
        self.id += 1
        cid = self.id
        msg = json.dumps({"id": cid, "method": method, "params": params or {}}).encode()
        mask = os.urandom(4)
        hdr = bytearray([0x81])
        ln = len(msg)
        if ln < 126:
            hdr.append(0x80 | ln)
        elif ln < 65536:
            hdr.append(0x80 | 126)
            hdr.extend(struct.pack(">H", ln))
        else:
            hdr.append(0x80 | 127)
            hdr.extend(struct.pack(">Q", ln))
        hdr.extend(mask)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(msg))
        self.s.sendall(bytes(hdr) + masked)
        while True:
            obj = json.loads(self._read_frame())
            if obj.get("id") == cid:
                return obj.get("result", {})
            self.events.append(obj)

    def eval(self, expr: str):
        r = self.call("Runtime.evaluate", {"expression": expr, "returnByValue": True})
        return r.get("result", {}).get("value")

    def close(self):
        try:
            self.s.close()
        except OSError:
            pass


def check_ui_in_chrome(dist_dir: Path):
    chrome = next(
        (
            Path(p)
            for p in (
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
                r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            )
            if Path(p).is_file()
        ),
        None,
    )
    if chrome is None:
        print("[SKIP] Headless UI check: Chrome/Edge not installed")
        return

    import functools
    import http.server
    import threading

    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def log_message(self, format, *args):
            pass

    srv = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(QuietHandler, directory=str(dist_dir))
    )
    http_port = srv.server_address[1]
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()

    # Pick a free CDP debugging port
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        cdp_port = s.getsockname()[1]

    with tempfile.TemporaryDirectory(prefix="tb_cdp_") as td:
        proc = subprocess.Popen(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                f"--remote-debugging-port={cdp_port}",
                f"--user-data-dir={td}",
                "--window-size=1280,840",
                f"http://127.0.0.1:{http_port}/",
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            ws_url = None
            for _ in range(40):
                try:
                    tabs = json.loads(
                        urllib.request.urlopen(f"http://127.0.0.1:{cdp_port}/json", timeout=2).read()
                    )
                    for tab in tabs:
                        if tab.get("type") == "page" and "webSocketDebuggerUrl" in tab:
                            ws_url = tab["webSocketDebuggerUrl"]
                            break
                    if ws_url:
                        break
                except Exception:
                    time.sleep(0.2)
            assert ws_url, "Failed to attach to headless Chrome CDP"

            cdp = MinimalCDP(ws_url)
            try:
                cdp.call("Runtime.enable")
                cdp.call("Log.enable")
                def wait_for_ui(expression, message):
                    for _ in range(50):
                        if cdp.eval(expression):
                            return
                        time.sleep(0.1)
                    raise AssertionError(message)

                wait_for_ui(
                    "document.querySelectorAll('header nav button').length === 3",
                    "Main navigation did not render",
                )

                def open_wizard_from_settings(label: str):
                    cdp.eval("document.querySelectorAll('header nav button')[2]?.click()")
                    btn_expr = (
                        "Array.from(document.querySelectorAll('main button'))"
                        f".find(b => b.textContent.trim() === {json.dumps(label)})"
                    )
                    wait_for_ui(f"Boolean({btn_expr})", f"Settings did not show '{label}' button")
                    cdp.eval(f"{btn_expr}.click()")
                    wait_for_ui(
                        "document.querySelectorAll('header nav button').length === 4",
                        "Setup Wizard tab did not appear in navigation",
                    )

                check_js = """(() => {
                  const de = document.documentElement;
                  const clipped = [];
                  for (const el of document.querySelectorAll('section, main, [role="dialog"]')) {
                    const r = el.getBoundingClientRect();
                    if (r.width === 0 || r.height === 0) continue;
                    const st = getComputedStyle(el);
                    if ((st.overflowY === 'hidden' || st.overflowY === 'clip') && el.scrollHeight > el.clientHeight + 2) {
                      clipped.push({tag: el.tagName, sh: el.scrollHeight, ch: el.clientHeight});
                    }
                  }
                  return {
                    scrollY: de.scrollHeight > window.innerHeight,
                    scrollX: de.scrollWidth > window.innerWidth,
                    clipped
                  };
                })()"""

                for w, h in ((1280, 840), (1020, 700)):
                    cdp.call(
                        "Emulation.setDeviceMetricsOverride",
                        {"width": w, "height": h, "deviceScaleFactor": 1, "mobile": False},
                    )
                    time.sleep(0.2)
                    for idx, name in ((0, "live"), (1, "moderation"), (2, "settings")):
                        cdp.eval(f"document.querySelectorAll('header nav button')[{idx}]?.click()")
                        time.sleep(0.2)
                        res = cdp.eval(check_js)
                        assert not res["scrollY"] and not res["scrollX"], f"{w}x{h} [{name}] page overflow: {res}"
                        assert not res["clipped"], f"{w}x{h} [{name}] clipped containers: {res['clipped']}"
                    open_wizard_from_settings("Мастер настройки")
                    time.sleep(0.2)
                    res = cdp.eval(check_js)
                    assert not res["scrollY"] and not res["scrollX"], f"{w}x{h} [wizard] page overflow: {res}"
                    assert not res["clipped"], f"{w}x{h} [wizard] clipped containers: {res['clipped']}"
                    cdp.eval("document.querySelectorAll('header nav button')[0]?.click()")
                    time.sleep(0.15)

                # Open Event Log modal from Settings
                cdp.eval("document.querySelectorAll('header nav button')[2]?.click()")
                journal_button = (
                    "Array.from(document.querySelectorAll('main button'))"
                    ".find(b => b.textContent.includes('Открыть журнал'))"
                )
                wait_for_ui(f"Boolean({journal_button})", "Settings did not show the journal button")
                cdp.eval(
                    f"{journal_button}.click()"
                )
                wait_for_ui(
                    "Boolean(document.querySelector('[role=\"dialog\"][aria-modal=\"true\"]'))",
                    "Journal modal failed to open",
                )

                cdp.eval("""(() => {
                    Object.defineProperty(navigator, 'clipboard', {
                        configurable: true,
                        value: {writeText: async () => { throw new Error('Clipboard denied'); }}
                    });
                    [...document.querySelectorAll('[role="dialog"][aria-modal="true"] button')]
                        .find(button => button.textContent.includes('Копировать')).click();
                })()""")
                assert cdp.eval(
                    "document.body.innerText.includes('Не удалось скопировать в буфер обмена')"
                ), "Clipboard failure did not show an error"
                assert not cdp.eval(
                    "document.body.innerText.includes('Журнал событий скопирован')"
                ), "Clipboard failure incorrectly showed a success message"
                cdp.eval("delete navigator.clipboard")

                cdp.eval("""(() => {
                    [...document.querySelectorAll('[role="dialog"][aria-modal="true"] button')]
                        .find(button => button.textContent.includes('Закрыть')).click();
                })()""")
                wait_for_ui(
                    "!document.querySelector('[role=\"dialog\"][aria-modal=\"true\"]')",
                    "Journal modal failed to close",
                )
                cdp.eval("""(() => {
                    [...document.querySelectorAll('main button')].find(
                        button => button.textContent.includes('Остановить')
                    ).click();
                })()""")
                time.sleep(0.15)
                cdp.eval("""(() => {
                    const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
                    const ranges = [...document.querySelectorAll('main input[type=range]')];
                    for (const [range, value] of [[ranges[0], '27'], [ranges[1], '34']]) {
                        set.call(range, value);
                        range.dispatchEvent(new Event('input', { bubbles: true }));
                    }
                    document.querySelectorAll('header nav button')[0].click();
                })()""")
                progress = "Number(document.querySelector('[role=progressbar]')?.getAttribute('aria-valuenow'))"
                wait_for_ui(f"{progress} > 0", "Playback progress did not render")
                first = cdp.eval(progress)
                wait_for_ui(f"{progress} > {first}", "Playback progress did not advance while playing")
                before_switch = cdp.eval(progress)
                cdp.eval("document.querySelectorAll('header nav button')[2].click()")
                wait_for_ui(
                    "[...document.querySelectorAll('main input[type=range]')].map(input => input.value).join(',') === '27,34'",
                    "Slider changes were lost after switching tabs",
                )
                cdp.eval("document.querySelectorAll('header nav button')[0].click()")
                wait_for_ui(f"{progress} > 0", "Playback progress did not render after returning to Live")
                assert cdp.eval(progress) >= before_switch, "Playback progress jumped backwards after switching tabs"

                cdp.eval("document.querySelector('header button[title=\"RU / EN\"]').click()")
                time.sleep(0.15)
                assert cdp.eval("document.documentElement.lang") == "en"
                for w, h in ((1280, 840), (1020, 700)):
                    cdp.call("Emulation.setDeviceMetricsOverride",
                             {"width": w, "height": h, "deviceScaleFactor": 1, "mobile": False})
                    cdp.eval("document.querySelectorAll('header nav button')[2].click()")
                    time.sleep(0.15)
                    res = cdp.eval(check_js)
                    assert not res["scrollY"] and not res["scrollX"] and not res["clipped"], (w, "TrackBridge Settings", res)
                    open_wizard_from_settings("Setup Wizard")
                    time.sleep(0.15)
                    res = cdp.eval(check_js)
                    assert not res["scrollY"] and not res["scrollX"] and not res["clipped"], (w, "Setup Wizard", res)
                    assert cdp.eval(
                        "document.querySelector('main').innerText.includes('Installation and first run')"
                    ), "The wizard is missing the installation link"

                errors = [
                    e
                    for e in cdp.events
                    if e.get("method") == "Runtime.exceptionThrown"
                    or (
                        e.get("method") == "Log.entryAdded"
                        and e.get("params", {}).get("entry", {}).get("level") == "error"
                    )
                ]
                assert not errors, f"Browser console/runtime errors detected: {errors}"
                print("[PASS] Headless Chrome UI check: 8/8 viewportxview zero-scroll, Journal modal OK, 0 console/network errors")
            finally:
                cdp.close()
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
            srv.shutdown()


def check_release_dir(release_dir: Path, expected_version: str):
    setup = release_dir / f"TrackBridge-{expected_version}-setup.exe"
    zip_path = release_dir / f"TrackBridge-{expected_version}-win.zip"
    sums_path = release_dir / "TrackBridge-SHA256SUMS.txt"
    update_json_path = release_dir / "TrackBridge-update.json"

    for p in (setup, zip_path, sums_path, update_json_path):
        assert p.is_file(), f"Missing release artifact: {p}"

    assert setup.read_bytes()[:2] == b"MZ", f"Installer is not a valid MZ executable: {setup}"

    expected_zip_files = {
        "TrackBridge.exe",
        "WebView2Loader.dll",
        "README.md",
        "README.html",
        "LICENSE.txt",
        "THIRD-PARTY-NOTICES.txt",
        "CHANGELOG.md",
    }
    with zipfile.ZipFile(zip_path) as zf:
        names = set(zf.namelist())
        assert names == expected_zip_files, f"ZIP entries mismatch: got={sorted(names)} want={sorted(expected_zip_files)}"
        for info in zf.infolist():
            assert info.compress_type == zipfile.ZIP_DEFLATED, f"ZIP entry not deflated: {info.filename}"
        with tempfile.TemporaryDirectory(prefix="tb_zip_test_") as td:
            zf.extractall(td)
            zexe = Path(td) / "TrackBridge.exe"
            check_exe(zexe, expected_version)
            res = subprocess.run([str(zexe), "--self-test"], cwd=td, timeout=30)
            assert res.returncode == 0, "Packaged ZIP TrackBridge.exe --self-test failed"
            txt = (Path(td) / "self-test.txt").read_text(encoding="utf-8").strip()
            assert txt.startswith("PASS:"), f"Packaged ZIP self-test failed: {txt}"

    # Verify SHA256SUMS.txt
    sums_lines = [
        line.strip()
        for line in sums_path.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    assert len(sums_lines) >= 2, "TrackBridge-SHA256SUMS.txt is incomplete"
    recorded = {}
    for line in sums_lines:
        m = re.match(r"^([0-9a-fA-F]{64})\s+\*?(.+)$", line)
        assert m, f"Invalid SHA256SUMS line: {line}"
        digest, fname = m.group(1).lower(), m.group(2).strip()
        fpath = release_dir / fname
        assert fpath.is_file(), f"SHA256SUMS references missing file: {fname}"
        actual = hashlib.sha256(fpath.read_bytes()).hexdigest().lower()
        assert actual == digest, f"SHA-256 mismatch for {fname}: {actual} != {digest}"
        recorded[fname] = digest

    assert setup.name in recorded and zip_path.name in recorded, "Setup or ZIP missing from SHA256SUMS.txt"

    # Verify TrackBridge-update.json
    upd = json.loads(update_json_path.read_text(encoding="utf-8"))
    assert upd["version"] == expected_version, f"update.json version mismatch: {upd}"
    assert upd["archive"] == zip_path.name, f"update.json archive mismatch: {upd}"
    assert upd["sha256"].lower() == recorded[zip_path.name], "update.json sha256 mismatch"
    print(f"[PASS] Release bundle check: setup.exe, win.zip (7 files + --self-test), SHA256SUMS, update.json")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--release-dir", type=Path, default=None)
    parser.add_argument("--expected-version", type=str, default=None)
    parser.add_argument("--skip-ui", action="store_true")
    args = parser.parse_args()

    pkg_ver = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))["version"]
    expected_version = args.expected_version or pkg_ver

    exe = ROOT / "src-tauri" / "target" / "release" / "TrackBridge.exe"
    dll = ROOT / "src-tauri" / "WebView2Loader.dll"
    check_exe(exe, expected_version)
    check_self_test_and_gui_smoke(exe, dll)

    if not args.skip_ui:
        check_ui_in_chrome(ROOT / "dist")

    if args.release_dir is not None:
        rdir = args.release_dir if args.release_dir.is_absolute() else (ROOT / args.release_dir)
        check_release_dir(rdir, expected_version)

    print("\nALL TRACKBRIDGE SMOKE CHECKS PASSED.")


if __name__ == "__main__":
    main()
