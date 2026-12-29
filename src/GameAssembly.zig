const GameAssembly = @This();
const std = @import("std");

const nt = @import("nt.zig");
const die = @import("common.zig").die;

handle: std.os.windows.PVOID,

pub const LoadError = error{LoadDllFailed};

pub fn load(syscall: *nt.Syscall) LoadError!GameAssembly {
    const w = std.os.windows;

    var assembly: GameAssembly = undefined;
    return switch (w.ntdll.LdrLoadDll(
        null, // DllPath
        null, // DllCharacteristics
        &.initZ(&.{ 'G', 'a', 'm', 'e', 'A', 's', 's', 'e', 'm', 'b', 'l', 'y', '.', 'd', 'l', 'l' }),
        &assembly.handle,
    )) {
        .SUCCESS => assembly,
        else => |status| syscall.fail(error.LoadDllFailed, status),
    };
}

const CryptoStr = union(enum) {
    prod: usize,
    beta: usize,
};

const OffsetsFile = struct {
    timestamp: u32,
    general: Offsets,
};

const Version = struct {
    version: []const u8,
    offsets: OffsetsFile,
};

const Offsets = struct {
    IsLoadMHYBase: usize,
    @"System.Runtime.InteropServices.Marshal::PtrToStringAnsi": usize,
    @"Foundation.Assets::SetLoginSettingByJson": usize,
    @"MiHoYo.SDK.SDKDelegate.LoadFileDelegate::Invoke": usize,
    sdk_rsa_keys: []const usize,
    crypto_str: CryptoStr,
    @"MiHoYo.SDK.DeviceFPManager::GetDeviceFP": usize,
    static_table: usize,
    @"System.Security.Cryptography.RSA::Create": usize,
    @"System.Security.Cryptography.RSA::FromXmlString": usize,
    @"Foundation.RSAUtil::PublicRsaKey": usize,
    dither_alpha_strings: []const usize,
    @"MoleMole.UIMainCityMiniMenuWidgetController::RefreshGachaTimeIcon": usize = 0,

    pub const Tag = std.meta.FieldEnum(Offsets);
};

const versions: []const Version = @import("versions");
var active_offsets: Offsets = undefined; // populated by `loadExternalOffsets`

var offsets_buf: [4096]u8 = undefined;
var runtime_sdk_rsa_keys: [8]usize = undefined;
var runtime_dither_alpha_strings: [8]usize = undefined;

pub inline fn add(g: GameAssembly, offset: Offsets.Tag) usize {
    return @intFromPtr(g.handle) + @field(active_offsets, @tagName(offset));
}

pub inline fn addIfConfigured(g: GameAssembly, offset: Offsets.Tag) ?usize {
    const relative = @field(active_offsets, @tagName(offset));
    if (relative == 0) return null;
    return @intFromPtr(g.handle) + relative;
}

pub fn cryptoStr(g: GameAssembly) usize {
    const relative = switch (active_offsets.crypto_str) {
        .prod, .beta => |value| value,
    };
    return @intFromPtr(g.handle) + relative;
}

/// TimeDateStamp จาก PE header ของ GameAssembly.dll
fn peTimestamp(g: GameAssembly) u32 {
    const base = @intFromPtr(g.handle);
    const pe_header_offset: *const u32 = @ptrFromInt(base + 0x3C);
    const timestamp: *const u32 = @ptrFromInt(base + pe_header_offset.* + 8);
    return timestamp.*;
}

pub inline fn group(_: GameAssembly, comptime tag: Offsets.Tag) []const usize {
    return @field(active_offsets, @tagName(tag));
}

pub fn address(g: GameAssembly, relative: usize) usize {
    return @intFromPtr(g.handle) + relative;
}

pub const String = opaque {
    pub fn allocZ(g: GameAssembly, content: [*:0]const u8) *String {
        const ptrToStringAnsi: *const fn ([*:0]const u8) callconv(.c) *String =
            @ptrFromInt(g.add(.@"System.Runtime.InteropServices.Marshal::PtrToStringAnsi"));

        return ptrToStringAnsi(content);
    }

    pub fn slice(string: *String) []const u16 {
        const len = @as(*u32, @ptrFromInt(@intFromPtr(string) + 16)).*;
        return @as([*]u16, @ptrFromInt(@intFromPtr(string) + 20))[0..len];
    }
};

pub fn setLoginSettingByJson(g: GameAssembly, json: [:0]const u8) void {
    const setLoginSettingByJsonImpl: *const fn (*const String) callconv(.c) void =
        @ptrFromInt(g.add(.@"Foundation.Assets::SetLoginSettingByJson"));
    setLoginSettingByJsonImpl(.allocZ(g, json.ptr));
}

pub fn setServerPublicKey(g: GameAssembly, rsa: *anyopaque) void {
    const statics: **anyopaque = @ptrFromInt(g.add(.static_table));
    @as(**anyopaque, @ptrFromInt(@intFromPtr(statics.*) +
        active_offsets.@"Foundation.RSAUtil::PublicRsaKey")).* = rsa;
}

pub fn loadExternalOffsets(g: GameAssembly) void {
    const game_timestamp = g.peTimestamp();

    var supported = false;
    active_offsets = std.mem.zeroInit(Offsets, .{
        .sdk_rsa_keys = @as([]const usize, &.{}),
        .crypto_str = CryptoStr{ .beta = 0 },
        .dither_alpha_strings = @as([]const usize, &.{}),
    });

    // 1. แบบ offsets/<version>.zon ที่ฝังตอนบิลด์
    for (versions) |*entry| {
        if (entry.offsets.timestamp != game_timestamp) continue;
        active_offsets = entry.offsets.general;
        supported = true;
        break;
    }

    // 2. แบบ offsets.zon ข้างเกม ใช้ทับค่าที่ฝังไว้
    if (applyOffsetsFile(game_timestamp, supported)) return;
    if (supported) return;

    die("Unsupported version (timestamp: 0x{X})", .{game_timestamp});
}

/// คืนค่า true เมื่อใช้ offsets.zon ข้างนอกที่ตรงกับเวอร์ชั่นเกมแล้ว
fn applyOffsetsFile(game_timestamp: u32, has_base: bool) bool {
    const handle = openFileWin32(&[_][*:0]const u8{ "offsets.zon", "Offsets.zon" }) orelse {
        createDefaultFile("offsets.zon", @embedFile("default_offsets.zon"));
        return false;
    };
    defer _ = win.CloseHandle(handle);

    var bytes_read: win.DWORD = 0;
    const ok = win.ReadFile(
        handle,
        &offsets_buf,
        @intCast(offsets_buf.len),
        &bytes_read,
        null,
    );
    if (ok == 0 or bytes_read == 0) return false;

    const source = offsets_buf[0..@intCast(bytes_read)];
    // ไฟล์ของเวอร์ชั่นอื่น (หรือแบบเก่าที่ไม่มี timestamp) จะไม่ถูกใช้
    const external_timestamp = parseScalar(source, "timestamp") orelse return false;
    if (external_timestamp != game_timestamp) return false;

    // เวอร์ชั่นที่ไม่ได้ฝังไว้ ต้องกรอกค่าครบทุกตัว
    const complete = applyExternalOffsets(source);
    return complete or has_base;
}

/// คืนค่า true เมื่ออ่านค่าที่จำเป็นได้ครบ
fn applyExternalOffsets(source: []const u8) bool {
    var complete = true;
    const info = @typeInfo(Offsets).@"struct";
    inline for (info.field_names, info.field_types) |field_name, field_type| {
        const optional = comptime std.mem.eql(u8, field_name, "MoleMole.UIMainCityMiniMenuWidgetController::RefreshGachaTimeIcon");
        var found = false;
        switch (field_type) {
            usize => {
                if (parseScalar(source, field_name)) |value| {
                    @field(active_offsets, field_name) = value;
                    found = true;
                }
            },
            []const usize => {
                const buffer = if (comptime std.mem.eql(u8, field_name, "sdk_rsa_keys"))
                    &runtime_sdk_rsa_keys
                else
                    &runtime_dither_alpha_strings;
                if (parseArray(source, field_name, buffer)) |values| {
                    @field(active_offsets, field_name) = values;
                    found = true;
                }
            },
            CryptoStr => {
                if (parseCryptoStr(source, field_name)) |value| {
                    @field(active_offsets, field_name) = value;
                    found = true;
                }
            },
            else => {},
        }
        if (!found and !optional) complete = false;
    }
    return complete;
}

fn parseScalar(source: []const u8, comptime name: []const u8) ?usize {
    const value_start = fieldValueStart(source, name) orelse return null;
    const token = numberToken(source[value_start..]) orelse return null;
    return parseNumber(token) catch null;
}

fn parseCryptoStr(source: []const u8, comptime name: []const u8) ?CryptoStr {
    const value_start = fieldValueStart(source, name) orelse return null;
    const rest = source[value_start..];
    const close = std.mem.indexOfScalar(u8, rest, '}') orelse return null;
    const body = rest[0..close];
    const eq = std.mem.indexOfScalar(u8, body, '=') orelse return null;
    const token = numberToken(body[eq + 1 ..]) orelse return null;
    const value = parseNumber(token) catch return null;

    if (std.mem.indexOf(u8, body[0..eq], ".prod") != null) return .{ .prod = value };
    if (std.mem.indexOf(u8, body[0..eq], ".beta") != null) return .{ .beta = value };
    return null;
}

fn parseArray(source: []const u8, comptime name: []const u8, output: []usize) ?[]const usize {
    const value_start = fieldValueStart(source, name) orelse return null;
    const open_rel = std.mem.indexOfScalar(u8, source[value_start..], '{') orelse return null;
    const open = value_start + open_rel + 1;
    const close_rel = std.mem.indexOfScalar(u8, source[open..], '}') orelse return null;
    const body = source[open .. open + close_rel];

    var index: usize = 0;
    var cursor: usize = 0;
    while (cursor < body.len) {
        const token = numberToken(body[cursor..]) orelse break;
        if (index == output.len) return null;
        output[index] = parseNumber(token) catch return null;
        index += 1;
        cursor += (@intFromPtr(token.ptr) - @intFromPtr(body[cursor..].ptr)) + token.len;
    }

    return if (index == 0) null else output[0..index];
}

fn fieldValueStart(source: []const u8, comptime name: []const u8) ?usize {
    const plain_field = "." ++ name;
    const quoted_field = ".@\"" ++ name ++ "\"";

    const field_start = std.mem.indexOf(u8, source, quoted_field) orelse
        (std.mem.indexOf(u8, source, plain_field) orelse return null);
    const eq_rel = std.mem.indexOfScalar(u8, source[field_start..], '=') orelse return null;
    return field_start + eq_rel + 1;
}

fn numberToken(source: []const u8) ?[]const u8 {
    var start: usize = 0;
    while (start < source.len and !isNumberChar(source[start])) start += 1;
    if (start == source.len) return null;

    var end = start;
    while (end < source.len and isNumberChar(source[end])) end += 1;
    return source[start..end];
}

fn parseNumber(token: []const u8) !usize {
    if (std.mem.startsWith(u8, token, "0x") or std.mem.startsWith(u8, token, "0X"))
        return std.fmt.parseUnsigned(usize, token[2..], 16);

    return std.fmt.parseUnsigned(usize, token, 10);
}

fn isNumberChar(char: u8) bool {
    return std.ascii.isAlphanumeric(char) or char == 'x' or char == 'X';
}

fn openFileWin32(names: []const [*:0]const u8) ?win.HANDLE {
    for (names) |name| {
        const handle = win.CreateFileA(
            name,
            win.GENERIC_READ,
            win.FILE_SHARE_READ,
            null,
            win.OPEN_EXISTING,
            win.FILE_ATTRIBUTE_NORMAL,
            null,
        );
        if (handle != win.INVALID_HANDLE_VALUE)
            return handle;
    }

    return null;
}

fn createDefaultFile(name: [*:0]const u8, contents: []const u8) void {
    const handle = win.CreateFileA(
        name,
        win.GENERIC_WRITE,
        win.FILE_SHARE_READ,
        null,
        win.CREATE_NEW,
        win.FILE_ATTRIBUTE_NORMAL,
        null,
    );
    if (handle == win.INVALID_HANDLE_VALUE) return;
    defer _ = win.CloseHandle(handle);

    var bytes_written: win.DWORD = 0;
    _ = win.WriteFile(
        handle,
        contents.ptr,
        @intCast(contents.len),
        &bytes_written,
        null,
    );
}

const win = struct {
    const HANDLE = *anyopaque;
    const DWORD = u32;
    const BOOL = i32;
    const LPCSTR = [*:0]const u8;
    const LPCVOID = ?*const anyopaque;
    const LPVOID = ?*anyopaque;

    extern "kernel32" fn CreateFileA(
        lpFileName: LPCSTR,
        dwDesiredAccess: DWORD,
        dwShareMode: DWORD,
        lpSecurityAttributes: ?*anyopaque,
        dwCreationDisposition: DWORD,
        dwFlagsAndAttributes: DWORD,
        hTemplateFile: ?HANDLE,
    ) callconv(.winapi) HANDLE;

    extern "kernel32" fn ReadFile(
        hFile: HANDLE,
        lpBuffer: LPVOID,
        nNumberOfBytesToRead: DWORD,
        lpNumberOfBytesRead: ?*DWORD,
        lpOverlapped: ?*anyopaque,
    ) callconv(.winapi) BOOL;

    extern "kernel32" fn WriteFile(
        hFile: HANDLE,
        lpBuffer: LPCVOID,
        nNumberOfBytesToWrite: DWORD,
        lpNumberOfBytesWritten: ?*DWORD,
        lpOverlapped: ?*anyopaque,
    ) callconv(.winapi) BOOL;

    extern "kernel32" fn CloseHandle(hObject: HANDLE) callconv(.winapi) BOOL;

    const INVALID_HANDLE_VALUE: HANDLE = @ptrFromInt(std.math.maxInt(usize));
    const GENERIC_READ = 0x80000000;
    const GENERIC_WRITE = 0x40000000;
    const FILE_SHARE_READ = 1;
    const CREATE_NEW = 1;
    const OPEN_EXISTING = 3;
    const FILE_ATTRIBUTE_NORMAL = 0x80;
};
