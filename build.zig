const std = @import("std");

pub fn build(b: *std.Build) !void {
    const target = b.standardTargetOptions(.{ .default_target = .{ .os_tag = .windows } });
    const optimize = b.standardOptimizeOption(.{});

    // รวม offsets/*.zon ทุกเวอร์ชั่นเป็นไฟล์เดียว
    const collect_offsets_exe = b.addExecutable(.{
        .name = "collect-offsets",
        .root_module = b.createModule(.{
            .optimize = .debug,
            .target = b.graph.host,
            .root_source_file = b.path("build/collect-offsets.zig"),
        }),
    });
    const collect_offsets = b.addRunArtifact(collect_offsets_exe);
    collect_offsets.expectExitCode(0);

    b.dependOnDirectoryContents(b.path("offsets"));

    var offsets_dir = try b.root.openDir(b.graph.io, "offsets", .{ .iterate = true });
    defer offsets_dir.close(b.graph.io);
    var offsets_dir_entries = offsets_dir.iterateAssumeFirstIteration();
    while (try offsets_dir_entries.next(b.graph.io)) |entry| {
        if (entry.kind != .file or !std.mem.endsWith(u8, entry.name, ".zon"))
            continue;

        collect_offsets.addFileArg2(b.path(b.fmt("offsets/{s}", .{entry.name})), .{});
    }
    const versions_zon = collect_offsets.captureStdOut(.{ .basename = "versions.zon" });

    const launcher = b.addExecutable(.{
        .name = "Kafka",
        .win32_manifest = b.addWriteFiles().add(
            "launcher.manifest",
            @embedFile("win32_manifest.xml"),
        ),
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/launcher.zig"),
            .target = target,
            .optimize = optimize,
        }),
    });
    b.installArtifact(launcher);

    const dynlib = b.addLibrary(.{
        .name = "Unknown_Realm",
        .linkage = .dynamic,
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/dynlib.zig"),
            .target = target,
            .optimize = optimize,
        }),
    });
    dynlib.root_module.addAnonymousImport("versions", .{ .root_source_file = versions_zon });
    // offsets.zon ที่ root คือแม่แบบของไฟล์ที่ patch สร้างในโฟลเดอร์เกม
    dynlib.root_module.addAnonymousImport("default_offsets.zon", .{ .root_source_file = b.path("offsets.zon") });
    b.installArtifact(dynlib);

    const assets_dir = b.root.openDir(b.graph.io, "assets", .{ .iterate = true }) catch |err| {
        std.debug.panic("unable to open assets directory: {t}", .{err});
    };
    defer assets_dir.close(b.graph.io);

    var it = assets_dir.iterateAssumeFirstIteration();
    while (it.next(b.graph.io) catch @panic("failed to read dir")) |entry| {
        if (std.mem.startsWith(u8, entry.name, ".") or entry.kind != .file)
            continue;

        dynlib.root_module.addAnonymousImport(
            entry.name,
            .{ .root_source_file = b.path(b.fmt("assets/{s}", .{entry.name})) },
        );
    }
}
