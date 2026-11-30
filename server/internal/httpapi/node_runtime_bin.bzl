"""Expose the pinned rules_nodejs runtime as a single-file target."""

def _node_runtime_bin_impl(ctx):
    toolchain = ctx.toolchains["@rules_nodejs//nodejs:runtime_toolchain_type"]
    node = toolchain.nodeinfo.node
    if node == None:
        fail("nodejs runtime toolchain has no node binary")
    return [
        DefaultInfo(
            files = depset([node]),
            runfiles = ctx.runfiles(files = [node]),
        ),
    ]

node_runtime_bin = rule(
    implementation = _node_runtime_bin_impl,
    toolchains = ["@rules_nodejs//nodejs:runtime_toolchain_type"],
)
