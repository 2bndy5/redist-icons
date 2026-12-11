# The icon packs of this repository (crates/*): what each redistributes,
# and which of them a change or a release concerns.

# The repository root (this file's directory's parent).
const ROOT = path self ..

# Every pack: its directory under crates/, its crate name, the npm package
# it redistributes (crates/<dir>/package.json's other dependency than the
# bun workspace's `common`), and its generator task in the root
# package.json (`bun run gen:<task>`).
export def all-packs []: nothing -> table<dir: string, crate: string, npm: string, task: string> {
    let scripts = open ($ROOT | path join package.json) | get scripts
    glob ($ROOT | path join crates/*/Cargo.toml)
    | sort
    | each {|manifest|
        let dir = $manifest | path dirname | path basename
        let npm = (
            open ($manifest | path dirname | path join package.json)
            | get dependencies
            | columns
            | where $it != common
            | first
        )
        let task = (
            $scripts
            | transpose name cmd
            | where {|s| $s.name starts-with "gen:" and ($s.cmd | str contains $"crates/($dir) ") }
            | first
            | get name
            | str replace "gen:" ""
        )
        {dir: $dir, crate: (open $manifest | get package.name), npm: $npm, task: $task}
    }
}

# The packs (directories under crates/) whose package.json HEAD changed
# since it branched off `base` (their merge base: changes made on `base`
# since then are not HEAD's), in the git repository of the current
# directory, sorted.
export def changed-packs [base: string]: nothing -> list<string> {
    ^git diff --name-only $"($base)...HEAD" -- "crates/*/package.json"
    | lines
    | where $it != ""
    | each { path split | get 1 }
    | uniq
    | sort
}
