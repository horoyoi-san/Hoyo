const std = @import("std");

pub fn main(init: std.process.Init) !void {
    const io = init.io;
    var stdout_buffer: [4096]u8 = undefined;
    var stdout_writer = std.Io.File.writerStreaming(.stdout(), io, &stdout_buffer);

    try stdout_writer.interface.writeAll(".{\n");

    const args_slice = try init.minimal.args.toSlice(init.arena.allocator());
    for (args_slice[1..]) |path_to_offsets_file| {
        const path_base = std.Io.Dir.path.basename(path_to_offsets_file);
        const version_name = std.Io.Dir.path.stem(path_base);

        const offsets_file = try std.Io.Dir.openFile(.cwd(), io, path_to_offsets_file, .{});
        defer offsets_file.close(io);
        var offsets_file_read_buffer: [4096]u8 = undefined;
        var offsets_file_reader = offsets_file.reader(io, &offsets_file_read_buffer);

        try stdout_writer.interface.writeAll("    .{\n");
        try stdout_writer.interface.print("        .version = {q},\n", .{version_name});
        try stdout_writer.interface.writeAll("        .offsets = ");
        if (try offsets_file_reader.interface.takeDelimiter('\n')) |line| {
            try stdout_writer.interface.print("{s}", .{line});
        }
        while (try offsets_file_reader.interface.takeDelimiter('\n')) |line| {
            try stdout_writer.interface.print("\n        {s}", .{line});
        }
        try stdout_writer.interface.writeAll(",\n    },\n");
    }

    try stdout_writer.interface.writeAll("}\n");
    try stdout_writer.interface.flush();
}
