const std = @import("std");
pub fn build(b: *std.Build) void {
const exe = b.addExecutable(.{ .name = "subscribe", .root_source_file = .{ .path = "examples/subscribe.zig" } });
b.installArtifact(exe);
}
