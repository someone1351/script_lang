import re
from pathlib import Path

CONFIG_FILE = "concat.conf"

# Comment tokens (configured for Rust / C-like syntax)
SINGLE_COMMENT = "//"
MULTI_COMMENT_START = "/*"
MULTI_COMMENT_END = "*/"

SKIP_EXT = {
    ".exe", ".dll", ".png", ".jpg", ".jpeg", ".gif", ".ico",
    ".zip", ".pdf", ".bin", ".woff", ".woff2", ".ttf", ".eot",
    ".mp3", ".mp4", ".webm"
}

# Matches valid single-quoted char literals ('a', '\n', '\x7f', '\u{1F600}')
CHAR_LITERAL_RE = re.compile(
    r"^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\r\n])'"
)

# Matches Rust raw string openings: r", r#", r##", br", br#", cr#", etc.
RAW_STRING_START_RE = re.compile(r"^(?:b|c)?r(#*)\"")

# Punctuation/delimiters safe to strip surrounding horizontal spaces around
COMPACT_SYMBOLS_RE = re.compile(r"[ \t]*(=>|->|::|\.\.|[{}\(\)\[\],;:=])[ \t]*")

# Collapses 2 or more consecutive horizontal spaces/tabs into a single space
MULTI_SPACE_RE = re.compile(r"[ \t]{2,}")


def process_code_segment(segment: str, compact_symbols: bool, collapse_spaces: bool) -> str:
    """Applies symbol compaction and multi-space collapsing to non-string, non-comment code."""
    if compact_symbols:
        segment = COMPACT_SYMBOLS_RE.sub(r"\1", segment)
    if collapse_spaces:
        segment = MULTI_SPACE_RE.sub(" ", segment)
    return segment

def parse_config(config_path: Path):
    options = {
        "strip_comments": False,
        "strip_blank_lines": False,
        "strip_leading_ws": False,
        "strip_trailing_ws": False,
        "compact_symbols": False,
        "collapse_spaces": False,
    }
    global_excludes = []
    jobs = []

    for line_num, raw_line in enumerate(config_path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue

        if line.startswith("@"):
            if "=" not in line:
                print(f"[Warning] Skipping malformed setting on line {line_num}: {line}")
                continue
            key, val = [part.strip() for part in line[1:].split("=", 1)]
            if " #" in val:
                val = val.split(" #", 1)[0].strip()

            if key == "exclude":
                if not val:
                    # Allow "@exclude =" to reset active excludes mid-file
                    global_excludes.clear()
                else:
                    for item in val.split():
                        clean_ex = item.replace("\\", "/")
                        if clean_ex:
                            global_excludes.append(clean_ex)
                continue

            bool_val = val.lower() in {"true", "1", "yes", "on"}
            if key in options:
                options[key] = bool_val
            else:
                print(f"[Warning] Unknown setting '@{key}' on line {line_num}")
            continue

        if "=>" not in line:
            print(f"[Warning] Skipping line {line_num} (missing '=>'): {line}")
            continue

        left, right = line.split("=>", 1)
        out_name = right.strip()

        raw_targets = []
        normal_targets = []
        rem_targets = []
        for token in left.split():
            if token.startswith("rem:"):
                clean_path = token[4:].replace("\\", "/")
                if clean_path:
                    rem_targets.append(clean_path)
            elif token.startswith("raw:"):
                clean_path = token[4:].replace("\\", "/")
                if clean_path:
                    raw_targets.append((clean_path, True))
            else:
                clean_path = token.replace("\\", "/")
                if clean_path:
                    normal_targets.append((clean_path, False))

        targets = list(dict.fromkeys(raw_targets + normal_targets))
        excludes = list(dict.fromkeys(global_excludes + rem_targets))
        if targets and out_name:
            # Snapshot the current state of options and excludes at this point in the file
            jobs.append((targets, excludes, out_name, options.copy()))

    return jobs


def clean_code(text: str, options: dict) -> str:
    # Normalize Windows CRLF / lone CR to LF
    text = text.replace("\r\n", "\n").replace("\r", "\n")

    strip_comments = options["strip_comments"]
    strip_leading = options["strip_leading_ws"]
    compact_symbols = options["compact_symbols"]
    collapse_spaces = options["collapse_spaces"]

    if strip_comments or strip_leading or compact_symbols or collapse_spaces:
        out = []
        code_buf = []
        i = 0
        n = len(text)
        in_string = None
        at_line_start = True

        def flush_code_buf():
            if code_buf:
                chunk = "".join(code_buf)
                if compact_symbols or collapse_spaces:
                    chunk = process_code_segment(chunk, compact_symbols, collapse_spaces)
                out.append(chunk)
                code_buf.clear()

        while i < n:
            ch = text[i]

            # 1. Inside a standard double-quoted or backtick string
            if in_string:
                out.append(ch)
                if ch == "\\" and i + 1 < n:
                    out.append(text[i + 1])
                    i += 2
                    at_line_start = False
                    continue
                if ch == in_string:
                    in_string = None
                at_line_start = (ch == "\n")
                i += 1
                continue

            # 2. Skip leading indentation whitespace at start of code lines
            if strip_leading and at_line_start and ch in (" ", "\t"):
                i += 1
                continue

            # 3. Rust raw string literal (r"...", r#"..."#, br#"..."#)
            if ch in ("r", "b", "c") and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
                raw_m = RAW_STRING_START_RE.match(text[i:])
                if raw_m:
                    flush_code_buf()
                    hashes = raw_m.group(1)
                    open_len = len(raw_m.group(0))
                    close_seq = '"' + hashes
                    end_idx = text.find(close_seq, i + open_len)
                    if end_idx == -1:
                        out.append(text[i:])
                        break
                    end_pos = end_idx + len(close_seq)
                    snippet = text[i:end_pos]
                    out.append(snippet)
                    at_line_start = snippet.endswith("\n")
                    i = end_pos
                    continue

            # 4. Enter standard double-quoted or backtick string
            if ch in ('"', "`"):
                flush_code_buf()
                in_string = ch
                out.append(ch)
                at_line_start = False
                i += 1
                continue

            # 5. Single quote: valid char literal only (ignores Rust lifetimes like 'a)
            if ch == "'":
                m = CHAR_LITERAL_RE.match(text[i:])
                if m:
                    flush_code_buf()
                    lit = m.group(0)
                    out.append(lit)
                    at_line_start = False
                    i += len(lit)
                    continue
                code_buf.append(ch)
                at_line_start = False
                i += 1
                continue

            # 6. Nested multi-line comment
            if strip_comments and MULTI_COMMENT_START and MULTI_COMMENT_END and text.startswith(MULTI_COMMENT_START, i):
                depth = 1
                i += len(MULTI_COMMENT_START)
                while i < n and depth > 0:
                    if text.startswith(MULTI_COMMENT_START, i):
                        depth += 1
                        i += len(MULTI_COMMENT_START)
                    elif text.startswith(MULTI_COMMENT_END, i):
                        depth -= 1
                        i += len(MULTI_COMMENT_END)
                    else:
                        i += 1
                continue

            # 7. Single-line comment
            if strip_comments and SINGLE_COMMENT and text.startswith(SINGLE_COMMENT, i):
                newline_idx = text.find("\n", i + len(SINGLE_COMMENT))
                if newline_idx == -1:
                    break
                i = newline_idx
                continue

            code_buf.append(ch)
            at_line_start = (ch == "\n")
            i += 1

        flush_code_buf()
        text = "".join(out)

    # Line-level cleanup: trailing whitespace & blank lines
    if options["strip_trailing_ws"] or options["strip_blank_lines"]:
        lines = text.splitlines()
        if options["strip_trailing_ws"]:
            lines = [line.rstrip(" \t") for line in lines]
        if options["strip_blank_lines"]:
            lines = [line for line in lines if line.strip()]
        text = "\n".join(lines)

    return text

def build_bundle(root: Path, targets: list[tuple[str, bool]], excludes: list[str], out_name: str, options: dict):
    out_path = root / out_name
    entries = []
    seen_files = set()

    # Supports both path-based excludes (e.g., "old/compiler") and name-based excludes (e.g., "target", ".git")
    excluded_paths = [(root / ex).resolve() for ex in excludes if "/" in ex]
    excluded_names = {ex for ex in excludes if "/" not in ex}

    def is_excluded(file_path: Path, resolved_file: Path) -> bool:
        try:
            rel_parts = file_path.relative_to(root).parts
        except ValueError:
            rel_parts = file_path.parts

        if any(part in excluded_names for part in rel_parts):
            return True

        for ex_path in excluded_paths:
            if resolved_file == ex_path or ex_path in resolved_file.parents:
                return True
        return False

    def add_file(file_path: Path, is_raw: bool):
        resolved = file_path.resolve()
        if resolved in seen_files or is_excluded(file_path, resolved):
            return
        if file_path.suffix.lower() in SKIP_EXT:
            return

        try:
            content = file_path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            return

        seen_files.add(resolved)
        if is_raw:
            content = content.replace("\r\n", "\n").replace("\r", "\n")
        else:
            content = clean_code(content, options)

        try:
            rel_path = file_path.relative_to(root).as_posix()
        except ValueError:
            rel_path = file_path.as_posix()
        line_count = len(content.splitlines())
        entries.append((rel_path, content, line_count, is_raw))

    for target, is_raw in targets:
        target_path = root / target
        if target_path.is_file():
            add_file(target_path, is_raw)
        elif target_path.is_dir():
            for file_path in sorted(target_path.rglob("*")):
                if file_path.is_file():
                    add_file(file_path, is_raw)
        else:
            print(f"  [Warning] Path not found: {target}")

    with out_path.open("w", encoding="utf-8", newline="\n") as writer:
        writer.write(f"# File Index: `{out_name}` ({len(entries)} files)\n\n")
        for idx, (rel_path, _, line_count, is_raw) in enumerate(entries, start=1):
            raw_tag = " *(UNSTRIPPED)*" if is_raw else ""
            writer.write(f"{idx}. `{rel_path}` ({line_count} lines){raw_tag}\n")

        for rel_path, content, _, is_raw in entries:
            raw_tag = " *(UNSTRIPPED)*" if is_raw else ""
            writer.write(f"\n## `{rel_path}`{raw_tag}\n\n````\n{content}\n````\n")

    size_kb = out_path.stat().st_size / 1024
    print(f"Created {out_name} ({len(entries)} files, {size_kb:.1f} KB)")

def main():
    root = Path(__file__).resolve().parent
    config_path = root / CONFIG_FILE

    if not config_path.exists():
        print(f"Error: '{CONFIG_FILE}' not found in {root}")
        return

    jobs = parse_config(config_path)
    if not jobs:
        print(f"No valid rules found in '{CONFIG_FILE}'.")
        return

    for targets, excludes, out_name, job_options in jobs:
        build_bundle(root, targets, excludes, out_name, job_options)


if __name__ == "__main__":
    main()

