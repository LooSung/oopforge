"""Cargo workspace reading for archlint_slices.py: TOML, members, and the package each dependency names.

`parse` gives (data, None), or (None, "is not valid TOML (..)"). `Workspace`
reads a workspace root's members: the `workspace.members` globs, the crates it
is given, and every `path` dependency inside the workspace folder that has a
Cargo.toml, transitively, as cargo adds them. A `**` in a glob spans folders;
no glob matches inside cargo's build output: the workspace's `target/`, or a
`target/` that holds cargo's `CACHEDIR.TAG`. So a member folder named `target`
is read. An `exclude` entry, a glob or a folder at or above the
crate, drops all but the crates given. A member
Cargo.toml that is not TOML is kept in `broken` and read as empty. A
dependency names a workspace crate when its `path` points at one, else its
`package`, else its key; `workspace = true` reads [workspace.dependencies],
whose paths are relative to the root. `member_dependencies` keeps only the
entries whose `path` names a member, so a registry crate that shares a
member's name is not that member. A value of an unexpected type
(`target = 1`, `package.name = 3`, `members = "x"`) is read as absent.
`tomllib` (Python 3.11+) is imported inside `parse`, so importing this module
works on older Python. Pure stdlib.
"""
import glob
import os

DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def tomllib():
    try:
        import tomllib as module
    except ImportError:
        return None
    return module


def read(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        return fh.read()


def parse(text):
    """(data, None), or (None, S0 reason) when the text is not TOML."""
    module = tomllib()
    try:
        return module.loads(text), None
    except module.TOMLDecodeError as error:
        return None, f"is not valid TOML ({error})"


def dig(value, *keys):
    for key in keys:
        value = value.get(key) if isinstance(value, dict) else None
    return value


def name(crate):
    """A crate name with `-` and `_` as one character."""
    return crate.replace("_", "-")


def rel(path, root):
    return os.path.relpath(path, root).replace(os.sep, "/")


def _strings(value):
    return [item for item in value if isinstance(item, str)] if isinstance(value, list) else []


def _build_output(folder, path):
    """True for path inside folder's `target/`, or inside any `target/` that holds cargo's CACHEDIR.TAG."""
    parts = rel(path, folder).split("/")
    return any(part == "target" and (not index or os.path.isfile(os.path.join(folder, *parts[:index + 1], "CACHEDIR.TAG")))
               for index, part in enumerate(parts))


def _expand(folder, patterns):
    """Folders the globs match below folder; `**` spans folders, never into cargo's build output."""
    found = (p for pattern in patterns for p in glob.glob(os.path.join(glob.escape(folder), pattern), recursive=True))
    return {os.path.normpath(p) for p in found if not _build_output(folder, p)}


def _excluder(folder, data):
    """Test for a folder that an `exclude` entry names, by glob or as the folder or one above it."""
    entries = _strings(dig(data, "workspace", "exclude"))
    roots = _expand(folder, entries) | {os.path.normpath(os.path.join(folder, p)) for p in entries}
    return lambda path: any(path == r or path.startswith(r.rstrip(os.sep) + os.sep) for r in roots)


def _members(folder, data, excluded):
    found = _expand(folder, _strings(dig(data, "workspace", "members")))
    if isinstance(data.get("package"), dict):
        found.add(os.path.normpath(folder))
    return {p for p in found if not excluded(p) and os.path.isfile(os.path.join(p, "Cargo.toml"))}


def _package_name(manifest, crate):
    found = dig(manifest, "package", "name")
    return found if isinstance(found, str) else os.path.basename(crate)


def _target(spec, base):
    """The folder a `path` dependency points at, or None."""
    path = spec.get("path") if isinstance(spec, dict) else None
    return os.path.normpath(os.path.join(base, path)) if isinstance(path, str) else None


class Workspace:
    """The members of the workspace whose root Cargo.toml in folder holds data; `given` crates always count."""

    def __init__(self, root, folder, data, given):
        self.root, self.folder = root, os.path.normpath(folder)
        inherited = dig(data, "workspace", "dependencies")
        self.inherited = inherited if isinstance(inherited, dict) else {}
        self.crates, self.broken = {}, {}
        excluded = _excluder(folder, data)
        self._load(_members(folder, data, excluded) | set(given), excluded)
        self.crates = dict(sorted(self.crates.items()))
        self.names = {p: _package_name(m, p) for p, m in self.crates.items()}

    def _load(self, pending, excluded):
        """Parse each crate's Cargo.toml, adding the path dependencies cargo makes members, transitively."""
        pending = sorted(pending, reverse=True)
        while pending:
            crate = pending.pop()
            if crate in self.crates:
                continue
            data, error = parse(read(os.path.join(crate, "Cargo.toml")))
            self.crates[crate] = data or {}
            if error:
                self.broken[crate] = error
            targets = (_target(spec, base) for _, spec, base in self._specs(crate))
            pending += sorted(t for t in targets if t and self._joins(t, excluded))

    def _joins(self, crate, excluded):
        inside = os.path.relpath(crate, self.folder).split(os.sep)[0] != ".."
        return inside and not excluded(crate) and os.path.isfile(os.path.join(crate, "Cargo.toml"))

    def manifest(self, crate):
        return rel(os.path.join(crate, "Cargo.toml"), self.root)

    def _specs(self, crate):
        """(key, spec, folder its `path` is relative to) per dependency entry, `workspace = true` resolved."""
        manifest, targets = self.crates[crate], dig(self.crates[crate], "target")
        owners = [manifest] + [t for t in (targets.values() if isinstance(targets, dict) else ()) if isinstance(t, dict)]
        for table in (owner.get(kind) for owner in owners for kind in DEPENDENCY_TABLES):
            for key, spec in (table.items() if isinstance(table, dict) else ()):
                if isinstance(spec, dict) and spec.get("workspace") is True and key in self.inherited:
                    yield key, self.inherited[key], self.folder
                else:
                    yield key, spec, crate

    def member_dependencies(self, crate):
        """(key, package) per dependency entry whose `path` names a member."""
        for key, spec, base in self._specs(crate):
            if _target(spec, base) in self.names:
                yield key, self.names[_target(spec, base)]

    def dependencies(self, crate):
        """(key, package) per entry of every dependency table: a workspace crate by `path`, else `package`, else key."""
        for key, spec, base in self._specs(crate):
            package = spec.get("package") if isinstance(spec, dict) else None
            yield key, self.names.get(_target(spec, base)) or (package if isinstance(package, str) else key)
