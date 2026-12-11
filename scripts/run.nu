# Runs an external command, printing it first and its elapsed time after.
# Not for commands whose output is captured.
export def --wrapped run-cmd [...cmd: string] {
    print $"(ansi blue)\nRunning(ansi reset) ($cmd | str join ' ')"
    let elapsed = timeit {|| ^($cmd | first) ...($cmd | skip 1) }
    print $"(ansi magenta)($cmd | first) took ($elapsed)(ansi reset)"
}
