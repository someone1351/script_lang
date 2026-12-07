import re
from pathlib import Path

CONFIG_FILE = "concat.conf"

SKIP_EXT = {
    ".exe", ".dll", ".png", ".jpg", ".jpeg", ".gif", ".ico",
    ".zip", ".pdf", ".bin", ".woff", ".woff2", ".ttf", ".eot",
    ".mp3", ".mp4", ".webm"
}

# Matches valid single-quoted char literals (e.g., 'a', '\n', '\x7f', '\u{1F600}')
# so Rust lifetimes like 'a or 'static are NOT treated as unclosed strings.
CHAR_LITERAL_RE = re.compile(
    r"^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\r\n])'"
)

def parse_config(config_path: Path):
    options = {
        "single_comment": "",
        "multi_start": "",
        "multi_end": "",
        "strip_blank_lines": False,
    }
    jobs = []

    for line_num, raw_line in enumerate(config_path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue

        # Parse @settings
        if line.startswith("@"):
            if "=" not in line:
                print(f"[Warning] Skipping malformed setting on line {line_num}: {line}")
                continue
            key, val = [part.strip() for part in line[1:].split("=", 1)]
            # Strip optional inline '# ...' comment from setting value
            if " #" in val:
                val = val.split(" #", 1)[0].strip()

            if key == "single_comment":
                options["single_comment"] = val
            elif key == "multi_comment":
                parts = val.split()
                if len(parts) == 2:
                    options["multi_start"], options["multi_end"] = parts
                elif val:
                    print(f"[Warning] '@multi_comment' needs start and end separated by space (line {line_num})")
            elif key == "strip_blank_lines":
                options["strip_blank_lines"] = val.lower() in {"true", "1", "yes", "on"}
            else:
                print(f"[Warning] Unknown setting '@{key}' on line {line_num}")
            continue

        # Parse folder => output rules
        if "=>" not in line:
            print(f"[Warning] Skipping line {line_num} (missing '=>'): {line}")
            continue

        left, right = line.split("=>", 1)
        out_name = right.strip()
        folders = list(dict.fromkeys(left.split()))
        if folders and out_name:
            jobs.append((folders, out_name))

    return options, jobs

def clean_code(text: str, options: dict) -> str:
    single = options["single_comment"]
    m_start = options["multi_start"]
    m_end = options["multi_end"]

    if single or (m_start and m_end):
        out = []
        i = 0
        n = len(text)
        in_string = None  # Tracks '"' or '`'

        while i < n:
            ch = text[i]

            # Inside a double-quoted or backtick string
            if in_string:
                out.append(ch)
                if ch == "\\" and i + 1 < n:
                    out.append(text[i + 1])
                    i += 2
                    continue
                if ch == in_string:
                    in_string = None
                i += 1
                continue

            # Enter double-quoted or backtick string
            if ch in ('"', "`"):
                in_string = ch
                out.append(ch)
                i += 1
                continue

            # Single quote: only treat as char literal if it closes properly
            # (prevents Rust lifetimes like 'a or 'static from breaking comment parsing)
            if ch == "'":
                m = CHAR_LITERAL_RE.match(text[i:])
                if m:
                    lit = m.group(0)
                    out.append(lit)
                    i += len(lit)
                    continue
                out.append(ch)
                i += 1
                continue

            # Multi-line comment start
            if m_start and m_end and text.startswith(m_start, i):
                end_idx = text.find(m_end, i + len(m_start))
                if end_idx == -1:
                    break
                i = end_idx + len(m_end)
                continue

            # Single-line comment start
            if single and text.startswith(single, i):
                newline_idx = text.find("\n", i + len(single))
                if newline_idx == -1:
                    break
                i = newline_idx  # Preserve '\n'
                continue

            out.append(ch)
            i += 1

        text = "".join(out)

    # Remove lines that are empty or contain only whitespace
    if options["strip_blank_lines"]:
        lines = [line for line in text.splitlines() if line.strip()]
        text = "\n".join(lines)

    return text

def build_bundle(root: Path, folders: list[str], out_name: str, options: dict):
    out_path = root / out_name
    file_count = 0

    with out_path.open("w", encoding="utf-8", newline="\n") as writer:
        for folder in folders:
            target_dir = root / folder
            if not target_dir.is_dir():
                print(f"  [Warning] Folder not found: {folder}")
                continue

            for file_path in sorted(target_dir.rglob("*")):
                if not file_path.is_file():
                    continue
                if file_path.suffix.lower() in SKIP_EXT:
                    continue

                try:
                    content = file_path.read_text(encoding="utf-8")
                except (UnicodeDecodeError, OSError):
                    continue

                content = clean_code(content, options)

                rel_path = file_path.relative_to(root).as_posix()
                mid = f"===== {rel_path} ======="
                bar = "=" * len(mid)
                header = f"\n{bar}\n{mid}\n{bar}\n"

                writer.write(header + content + "\n")
                file_count += 1

    size_kb = out_path.stat().st_size / 1024
    print(f"Created {out_name} ({file_count} files, {size_kb:.1f} KB)")

def main():
    root = Path(__file__).resolve().parent
    config_path = root / CONFIG_FILE

    if not config_path.exists():
        print(f"Error: '{CONFIG_FILE}' not found in {root}")
        return

    options, jobs = parse_config(config_path)
    if not jobs:
        print(f"No valid rules found in '{CONFIG_FILE}'.")
        return

    for folders, out_name in jobs:
        build_bundle(root, folders, out_name, options)

if __name__ == "__main__":
    main()

