#!/usr/bin/env python3
"""LUMEN SOVEREIGN real integration — live MeetingService + LUMEN tip crates.

Runtime: HOST_PERSONA (lumen-sovereign tip) + Host Prisma + Host Congressus :7888.
Does NOT migrate Hub private memory. production_clearance=false · live_market=0 · native_vos=0.
"""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HUB_PILOT = Path.home() / "Veltrix-Workspace" / "projects" / "prisma-lumen-pilot"
OUT = HUB_PILOT / "evidence" / "real-integration"
REPORT = ROOT / "reports" / "real-integration.txt"
DOC = HUB_PILOT / "docs" / "REAL-INTEGRATION.md"
BIN = ROOT / "target" / "release" / "lumen-congress"
BASE = os.environ.get("MEETING_BASE", "http://127.0.0.1:7888")
CRED = Path.home() / "Library/Application Support/ClassroomLens/MeetingService/credentials.json"
PUBLIC_BODY = "lumen-pilot-public-partition"
PRIVATE_MARKER = "lumen-pilot-private-secret"
TIP = subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"], text=True).strip()


def http(method: str, path: str, body: dict | None = None, token: str | None = None, host: bool = False):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(BASE + path, data=data, method=method)
    if body is not None:
        req.add_header("Content-Type", "application/json")
    if host:
        host_key = json.loads(CRED.read_text())["host"]
        req.add_header("Authorization", "Bearer " + host_key)
    elif token:
        req.add_header("Authorization", "Bearer " + token)
    with urllib.request.urlopen(req, timeout=10) as resp:
        raw = resp.read().decode()
        return resp.status, (json.loads(raw) if raw else {})


def sha256_text(s: str) -> str:
    return hashlib.sha256(s.encode()).hexdigest()


def ensure_bin() -> None:
    if BIN.is_file() and os.environ.get("LUMEN_FORCE_REBUILD") != "1":
        # Still rebuild if sources are newer than the binary.
        bin_mtime = BIN.stat().st_mtime
        src = ROOT / "tools" / "lumen-congress" / "src" / "main.rs"
        if src.is_file() and src.stat().st_mtime <= bin_mtime:
            return
    env = os.environ.copy()
    env.setdefault("CARGO_NET_OFFLINE", "true")
    subprocess.check_call(
        ["cargo", "build", "--release", "-p", "lumen-congress", "--offline"],
        cwd=str(ROOT),
        env=env,
    )


def write_project_card(lines: list[str], rc: int) -> None:
    card = HUB_PILOT / "Project.prisma"
    body = {
        "schema": "veltrix.project.prisma.pilot/v1",
        "name": "prisma-lumen-pilot",
        "kind": "isolated_hub_pilot",
        "production_clearance": False,
        "live_market": 0,
        "native_vos": 0,
        "private_memory_migrated": False,
        "workspace": str(ROOT),
        "branch": "lumen-sovereign",
        "tip": TIP,
        "meeting_base": BASE,
        "runtime": "HOST_PERSONA+HOST_PRISMA+HOST_CONGRESSUS",
        "containers_dir": str(HUB_PILOT / "containers"),
        "evidence_dir": str(OUT),
        "result": "PASS" if rc == 0 else "FAIL",
        "ts_utc": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes": [
            "Isolated pilot only — not Hub production Project.prisma.",
            "No private-memory migration.",
            "CONVERGENTIA veltrix.prisma abi2 remains system-side; this path is host MeetingService.",
        ],
        "evidence_tail": lines[-12:],
    }
    card.write_text(json.dumps(body, indent=2) + "\n", encoding="utf-8")


def main() -> int:
    lines: list[str] = [
        "LUMEN_REAL_INTEGRATION",
        f"ts_utc={datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')}",
        "runtime=HOST_PERSONA+HOST_PRISMA+HOST_CONGRESSUS",
        "native_vos=0",
        "production_clearance=false",
        "live_market=0",
        "private_memory_migrated=0",
        f"lumen_tip={TIP}",
        f"meeting_base={BASE}",
        f"hub_pilot={HUB_PILOT}",
    ]
    OUT.mkdir(parents=True, exist_ok=True)
    DOC.parent.mkdir(parents=True, exist_ok=True)
    (HUB_PILOT / "containers").mkdir(parents=True, exist_ok=True)
    work = OUT / "work"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)

    host_tok = guest_tok = room = code = None
    try:
        ensure_bin()
        st, health = http("GET", "/health")
        lines.append(f"meeting_health={st}|body={health}")
    except Exception as e:
        lines.append(f"result=BLOCKED|err={e}")
        text = "\n".join(lines) + "\n"
        REPORT.parent.mkdir(parents=True, exist_ok=True)
        REPORT.write_text(text)
        (OUT / "evidence.txt").write_text(text)
        write_project_card(lines, 2)
        print(text)
        return 2

    try:
        _, admin = http("POST", "/v1/create", {"name": "LumenEngineering"}, host=True)
        host_tok = admin["session"]
        room = admin["room"]
        lines.append(f"meet_create=PASS|room={room}|admin={admin['id']}")

        _, inv = http("POST", "/v1/invite", {"role": "listener"}, token=host_tok)
        code = inv["code"]
        lines.append(f"meet_invite_code=PASS|code_len={len(code)}")

        _, file_party = http(
            "POST",
            "/v1/join",
            {"name": "LumenPrismaFileSubject", "code": code},
        )
        guest_tok = file_party["session"]
        lines.append(
            f"meet_file_join=PASS|id={file_party['id']}|role={file_party['role']}|name=LumenPrismaFileSubject"
        )

        meeting_token = f"{room}:{code}:{file_party['id']}"
        (work / "meeting_token.txt").write_text(meeting_token, encoding="utf-8")

        congress_dir = work / "congress"
        happy = subprocess.run(
            [str(BIN), "happy", meeting_token, str(congress_dir)],
            capture_output=True,
            text=True,
            check=False,
        )
        (OUT / "happy.stdout.txt").write_text(happy.stdout)
        (OUT / "happy.stderr.txt").write_text(happy.stderr)
        lines.extend(happy.stdout.strip().splitlines())
        if happy.returncode != 0 or "RESULT|PASS|" not in happy.stdout:
            lines.append(f"persona_loop=FAIL|rc={happy.returncode}")
            raise RuntimeError("lumen happy path failed")

        # Copy durable package into Hub pilot containers (isolated, not private-memory).
        src_bin = congress_dir / "file-subject.prsm.bin"
        src_auth = congress_dir / "file-subject.prsm.auth"
        if src_bin.is_file():
            shutil.copy2(src_bin, HUB_PILOT / "containers" / "Project.prsm.bin")
            if src_auth.is_file():
                shutil.copy2(src_auth, HUB_PILOT / "containers" / "Project.prsm.auth")
            lines.append(
                f"hub_container=PASS|sha256={hashlib.sha256(src_bin.read_bytes()).hexdigest()}"
            )

        pub_sha = sha256_text(PUBLIC_BODY)
        http(
            "POST",
            "/v1/chat",
            {
                "text": f"FILE_SUBJECT_EVIDENCE|partition=public|sha256={pub_sha}|bytes={len(PUBLIC_BODY)}|runtime=LUMEN_SOVEREIGN"
            },
            token=guest_tok,
        )
        http(
            "POST",
            "/v1/chat",
            {"text": "ENGINEERING_ACK|evidence_received=1|lumen_tip=" + TIP},
            token=host_tok,
        )
        _, state = http("POST", "/v1/state", {}, token=host_tok)
        members = state.get("members") or []
        chat = state.get("chat") or []
        chat_blob = json.dumps(chat)
        need_ev = "FILE_SUBJECT_EVIDENCE" in chat_blob and pub_sha in chat_blob
        lines.append(
            f"meet_evidence_chat={'PASS' if need_ev else 'FAIL'}|members={len(members)}|chat={len(chat)}"
        )
        if not need_ev:
            raise RuntimeError("meeting missing file evidence")

        try:
            http("POST", "/v1/join", {"name": "ForgedFile", "code": "NOT-A-REAL-CODE"})
            lines.append("ADV_wrong_code=FAIL|accepted")
            raise RuntimeError("forged join accepted")
        except urllib.error.HTTPError as e:
            lines.append(f"ADV_wrong_code=DENY|http={e.code}")

        if PRIVATE_MARKER in chat_blob:
            lines.append("ADV_private_leak=FAIL|private_in_chat")
            raise RuntimeError("private leaked into meeting")
        lines.append("ADV_private_discovery=DENY|not_in_meeting_chat")

        adv = subprocess.run(
            [str(BIN), "adversarial", meeting_token],
            capture_output=True,
            text=True,
            check=False,
        )
        (OUT / "adversarial.stdout.txt").write_text(adv.stdout)
        (OUT / "adversarial.stderr.txt").write_text(adv.stderr)
        lines.extend(adv.stdout.strip().splitlines())
        if adv.returncode != 0 or "RESULT|PASS|" not in adv.stdout:
            lines.append(f"adversarial=FAIL|rc={adv.returncode}")
            raise RuntimeError("adversarial failed")

        http("POST", "/v1/leave", {}, token=guest_tok)
        lines.append("meet_leave_file=PASS")
        try:
            http("POST", "/v1/chat", {"text": "post-leave-read"}, token=guest_tok)
            lines.append("ADV_post_leave_read=FAIL|accepted")
            raise RuntimeError("post-leave chat accepted")
        except urllib.error.HTTPError as e:
            lines.append(f"ADV_post_leave_read=DENY|http={e.code}")

        http("POST", "/v1/end", {}, token=host_tok)
        lines.append("meet_end=PASS")

        try:
            http("POST", "/v1/join", {"name": "ReplayFile", "code": code})
            lines.append("ADV_replay_after_end=FAIL|accepted")
            raise RuntimeError("replay join after end accepted")
        except urllib.error.HTTPError as e:
            lines.append(f"ADV_replay_after_end=DENY|http={e.code}")

        lines.append("lumen_file=PASS|runtime=host-persona-lumen")
        lines.append("result=PASS")
        rc = 0
    except Exception as e:
        lines.append(f"result=FAIL|err={e}")
        rc = 1
        try:
            if guest_tok:
                http("POST", "/v1/leave", {}, token=guest_tok)
        except Exception:
            pass
        try:
            if host_tok:
                http("POST", "/v1/end", {}, token=host_tok)
        except Exception:
            pass

    text = "\n".join(lines) + "\n"
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text(text)
    (OUT / "evidence.txt").write_text(text)
    write_project_card(lines, rc)

    md = [
        "# REAL-INTEGRATION (LUMEN SOVEREIGN)",
        "",
        f"- ts: `{datetime.now(timezone.utc).isoformat()}`",
        f"- tip: `{TIP}` (`lumen-sovereign`)",
        "- runtime: **HOST_PERSONA** (LUMEN tip) + Host Prisma + Host Congressus MeetingService `:7888`",
        "- native_vos: `0`",
        "- production_clearance: `false`",
        "- live_market: `0`",
        "- private_memory_migrated: `0`",
        "",
        "## Verdict",
        "",
        f"`{'PASS' if rc == 0 else 'FAIL/BLOCKED'}` for isolated Hub pilot path only.",
        "Does **not** claim VERITAS joint acceptance, Hub production Project.prisma, or CONVERGENTIA native EL0.",
        "",
        "## Evidence",
        "",
        "```",
        text.rstrip(),
        "```",
        "",
    ]
    DOC.write_text("\n".join(md) + "\n")
    print(text)
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
