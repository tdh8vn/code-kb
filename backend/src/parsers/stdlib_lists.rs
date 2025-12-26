//! Standard library lists for all supported languages.
//!
//! This module provides curated lists of standard library modules for each language.
//! These lists are used by ImportProcessor to distinguish between local project imports
//! and standard library imports without requiring external tool introspection.
//!
//! **Note**: User-configurable stdlib lists will be added in future (see BACKLOG task).

use crate::parsers::language_config::Language;

/// Get the standard library module list for a language.
pub fn get_stdlib_list(language: Language) -> &'static [&'static str] {
    match language {
        Language::Python => PYTHON_STDLIB,
        Language::JavaScript | Language::TypeScript => JAVASCRIPT_STDLIB,
        Language::Java => JAVA_STDLIB,
        Language::Rust => RUST_STDLIB,
        Language::Go => GO_STDLIB,
        Language::C | Language::Cpp => CPP_STDLIB,
        Language::Ruby => RUBY_STDLIB,
        Language::Php => PHP_STDLIB,
        Language::CSharp => CSHARP_STDLIB,
        Language::Kotlin => KOTLIN_STDLIB,
        Language::Swift => SWIFT_STDLIB,
        Language::Scala => SCALA_STDLIB,
        Language::Bash => BASH_STDLIB,
        Language::Html => HTML_STDLIB,
    }
}

/// Check if a module name is a standard library module.
pub fn is_stdlib_module(module_name: &str, language: Language) -> bool {
    let stdlib = get_stdlib_list(language);

    // Check exact match first
    if stdlib.contains(&module_name) {
        return true;
    }

    // Check if module_name starts with any stdlib prefix
    // Example: "os.path" starts with "os" (Python)
    //          "java.util.List" starts with "java.util" (Java)
    stdlib.iter().any(|&lib| {
        module_name == lib || module_name.starts_with(&format!("{}.", lib))
    })
}

// ============================================================================
// Python Standard Library (Python 3.12)
// ============================================================================

/// Python 3.12 standard library modules (200+ modules).
///
/// Source: https://docs.python.org/3/library/
pub const PYTHON_STDLIB: &[&str] = &[
    // Built-in modules
    "__future__", "__main__", "_thread",

    // Text Processing
    "string", "re", "difflib", "textwrap", "unicodedata", "stringprep", "readline", "rlcompleter",

    // Binary Data
    "struct", "codecs",

    // Data Types
    "datetime", "zoneinfo", "calendar", "collections", "collections.abc", "heapq", "bisect",
    "array", "weakref", "types", "copy", "pprint", "reprlib", "enum", "graphlib",

    // Numeric and Mathematical
    "numbers", "math", "cmath", "decimal", "fractions", "random", "statistics",

    // Functional Programming
    "itertools", "functools", "operator",

    // File and Directory Access
    "pathlib", "os.path", "fileinput", "stat", "filecmp", "tempfile", "glob", "fnmatch",
    "linecache", "shutil",

    // Data Persistence
    "pickle", "copyreg", "shelve", "marshal", "dbm", "sqlite3",

    // Data Compression and Archiving
    "zlib", "gzip", "bz2", "lzma", "zipfile", "tarfile",

    // File Formats
    "csv", "configparser", "tomllib", "netrc", "plistlib",

    // Cryptographic Services
    "hashlib", "hmac", "secrets",

    // Generic Operating System Services
    "os", "io", "time", "argparse", "getopt", "logging", "logging.config", "logging.handlers",
    "getpass", "curses", "curses.textpad", "curses.ascii", "curses.panel", "platform", "errno",
    "ctypes",

    // Concurrent Execution
    "threading", "multiprocessing", "multiprocessing.shared_memory", "concurrent",
    "concurrent.futures", "subprocess", "sched", "queue", "contextvars",

    // Networking and IPC
    "asyncio", "socket", "ssl", "select", "selectors", "signal", "mmap",

    // Internet Data Handling
    "email", "json", "mailbox", "mimetypes", "base64", "binascii", "quopri",

    // Structured Markup Processing
    "html", "html.parser", "html.entities", "xml", "xml.etree.ElementTree", "xml.dom",
    "xml.dom.minidom", "xml.dom.pulldom", "xml.sax", "xml.sax.handler", "xml.sax.saxutils",
    "xml.sax.xmlreader", "xml.parsers.expat",

    // Internet Protocols and Support
    "webbrowser", "wsgiref", "urllib", "urllib.request", "urllib.response", "urllib.parse",
    "urllib.error", "urllib.robotparser", "http", "http.client", "ftplib", "poplib", "imaplib",
    "smtplib", "uuid", "socketserver", "http.server", "http.cookies", "http.cookiejar",
    "xmlrpc", "xmlrpc.client", "xmlrpc.server", "ipaddress",

    // Multimedia Services
    "wave", "colorsys",

    // Internationalization
    "gettext", "locale",

    // Program Frameworks
    "turtle", "cmd", "shlex",

    // Graphical User Interfaces
    "tkinter", "tkinter.colorchooser", "tkinter.font", "tkinter.messagebox", "tkinter.scrolledtext",
    "tkinter.dnd", "tkinter.ttk", "tkinter.tix",

    // Development Tools
    "typing", "typing_extensions", "pydoc", "doctest", "unittest", "unittest.mock", "test",
    "test.support", "test.support.socket_helper", "test.support.script_helper",
    "test.support.bytecode_helper", "test.support.threading_helper", "test.support.os_helper",
    "test.support.import_helper", "test.support.warnings_helper",

    // Debugging and Profiling
    "bdb", "faulthandler", "pdb", "timeit", "trace", "tracemalloc",

    // Software Packaging and Distribution
    "distutils", "ensurepip", "venv", "zipapp",

    // Runtime Services
    "sys", "sysconfig", "builtins", "warnings", "dataclasses", "contextlib", "abc", "atexit",
    "traceback", "__future__", "gc", "inspect", "site",

    // Custom Python Interpreters
    "code", "codeop",

    // Importing Modules
    "importlib", "importlib.resources", "importlib.resources.abc", "importlib.metadata",
    "importlib.util", "pkgutil", "modulefinder", "runpy",

    // Python Language Services
    "ast", "symtable", "token", "keyword", "tokenize", "tabnanny", "pyclbr", "py_compile",
    "compileall", "dis", "pickletools",

    // MS Windows Specific
    "msvcrt", "winreg", "winsound",

    // Unix Specific
    "posix", "pwd", "grp", "termios", "tty", "pty", "fcntl", "resource", "syslog",

    // Superseded Modules
    "aifc", "audioop", "cgi", "cgitb", "chunk", "crypt", "imghdr", "mailcap", "msilib",
    "nis", "nntplib", "optparse", "ossaudiodev", "pipes", "smtpd", "sndhdr", "spwd",
    "sunau", "telnetlib", "uu", "xdrlib",
];

// ============================================================================
// JavaScript/TypeScript Standard Library (Node.js + Browser)
// ============================================================================

/// Node.js built-in modules + Browser Web APIs.
///
/// Sources:
/// - Node.js: https://nodejs.org/api/
/// - Browser: https://developer.mozilla.org/en-US/docs/Web/API
pub const JAVASCRIPT_STDLIB: &[&str] = &[
    // Node.js Built-in Modules
    "assert", "assert/strict", "async_hooks", "buffer", "child_process", "cluster", "console",
    "constants", "crypto", "dgram", "diagnostics_channel", "dns", "dns/promises", "domain",
    "events", "fs", "fs/promises", "http", "http2", "https", "inspector", "module", "net",
    "os", "path", "path/posix", "path/win32", "perf_hooks", "process", "punycode", "querystring",
    "readline", "readline/promises", "repl", "stream", "stream/promises", "stream/web",
    "string_decoder", "sys", "timers", "timers/promises", "tls", "trace_events", "tty", "url",
    "util", "util/types", "v8", "vm", "wasi", "worker_threads", "zlib",

    // Browser Web APIs (commonly used)
    "Window", "Document", "Element", "Node", "HTMLElement", "Event", "EventTarget",
    "XMLHttpRequest", "fetch", "Promise", "Array", "Object", "String", "Number", "Boolean",
    "Math", "Date", "RegExp", "Error", "JSON", "console", "setTimeout", "setInterval",
    "localStorage", "sessionStorage", "WebSocket", "FormData", "Blob", "File", "FileReader",
    "URL", "URLSearchParams", "Headers", "Request", "Response", "Crypto", "SubtleCrypto",
    "TextEncoder", "TextDecoder", "AbortController", "AbortSignal", "CustomEvent",
    "MessageEvent", "Notification", "Worker", "ServiceWorker", "BroadcastChannel",
    "IndexedDB", "Cache", "CacheStorage",
];

// ============================================================================
// Java Standard Library (Java 17)
// ============================================================================

/// Java 17 standard library packages.
///
/// Source: https://docs.oracle.com/en/java/javase/17/docs/api/
pub const JAVA_STDLIB: &[&str] = &[
    // Core Java packages
    "java.lang", "java.lang.annotation", "java.lang.constant", "java.lang.invoke",
    "java.lang.management", "java.lang.module", "java.lang.ref", "java.lang.reflect",

    // Utilities
    "java.util", "java.util.concurrent", "java.util.concurrent.atomic", "java.util.concurrent.locks",
    "java.util.function", "java.util.jar", "java.util.logging", "java.util.prefs", "java.util.random",
    "java.util.regex", "java.util.spi", "java.util.stream", "java.util.zip",

    // I/O
    "java.io", "java.nio", "java.nio.channels", "java.nio.channels.spi", "java.nio.charset",
    "java.nio.charset.spi", "java.nio.file", "java.nio.file.attribute", "java.nio.file.spi",

    // Networking
    "java.net", "java.net.http", "java.net.spi",

    // Text and Time
    "java.text", "java.text.spi", "java.time", "java.time.chrono", "java.time.format",
    "java.time.temporal", "java.time.zone",

    // Math
    "java.math",

    // Security
    "java.security", "java.security.cert", "java.security.interfaces", "java.security.spec",
    "javax.crypto", "javax.crypto.interfaces", "javax.crypto.spec", "javax.security.auth",
    "javax.security.auth.callback", "javax.security.auth.kerberos", "javax.security.auth.login",
    "javax.security.auth.spi", "javax.security.auth.x500", "javax.security.cert",
    "javax.security.sasl",

    // SQL
    "java.sql", "javax.sql", "javax.sql.rowset", "javax.sql.rowset.serial",
    "javax.sql.rowset.spi",

    // XML
    "javax.xml", "javax.xml.catalog", "javax.xml.crypto", "javax.xml.crypto.dom",
    "javax.xml.crypto.dsig", "javax.xml.crypto.dsig.dom", "javax.xml.crypto.dsig.keyinfo",
    "javax.xml.crypto.dsig.spec", "javax.xml.datatype", "javax.xml.namespace",
    "javax.xml.parsers", "javax.xml.stream", "javax.xml.stream.events", "javax.xml.stream.util",
    "javax.xml.transform", "javax.xml.transform.dom", "javax.xml.transform.sax",
    "javax.xml.transform.stax", "javax.xml.transform.stream", "javax.xml.validation",
    "javax.xml.xpath", "org.w3c.dom", "org.w3c.dom.bootstrap", "org.w3c.dom.events",
    "org.w3c.dom.ls", "org.w3c.dom.ranges", "org.w3c.dom.traversal", "org.w3c.dom.views",
    "org.xml.sax", "org.xml.sax.ext", "org.xml.sax.helpers",

    // JavaFX (if available)
    "javafx.animation", "javafx.application", "javafx.beans", "javafx.collections",
    "javafx.concurrent", "javafx.css", "javafx.event", "javafx.fxml", "javafx.geometry",
    "javafx.scene", "javafx.stage", "javafx.util",

    // Swing/AWT
    "java.awt", "java.awt.color", "java.awt.datatransfer", "java.awt.dnd", "java.awt.event",
    "java.awt.font", "java.awt.geom", "java.awt.im", "java.awt.im.spi", "java.awt.image",
    "java.awt.image.renderable", "java.awt.print", "javax.swing", "javax.swing.border",
    "javax.swing.colorchooser", "javax.swing.event", "javax.swing.filechooser", "javax.swing.plaf",
    "javax.swing.table", "javax.swing.text", "javax.swing.tree", "javax.swing.undo",

    // Management
    "javax.management", "javax.management.loading", "javax.management.modelmbean",
    "javax.management.monitor", "javax.management.openmbean", "javax.management.relation",
    "javax.management.remote", "javax.management.timer",

    // Naming
    "javax.naming", "javax.naming.directory", "javax.naming.event", "javax.naming.ldap",
    "javax.naming.ldap.spi", "javax.naming.spi",

    // Sound
    "javax.sound.midi", "javax.sound.midi.spi", "javax.sound.sampled", "javax.sound.sampled.spi",

    // Print
    "javax.print", "javax.print.attribute", "javax.print.attribute.standard", "javax.print.event",

    // Accessibility
    "javax.accessibility",

    // Beans
    "java.beans", "java.beans.beancontext",

    // RMI
    "java.rmi", "java.rmi.activation", "java.rmi.dgc", "java.rmi.registry", "java.rmi.server",
    "javax.rmi.ssl",

    // Scripting
    "javax.script",

    // Tools
    "javax.tools",

    // Transaction
    "javax.transaction.xa",

    // Annotation Processing
    "javax.annotation.processing", "javax.lang.model", "javax.lang.model.element",
    "javax.lang.model.type", "javax.lang.model.util",
];

// ============================================================================
// Rust Standard Library
// ============================================================================

/// Rust standard library crates and modules.
///
/// Source: https://doc.rust-lang.org/std/
pub const RUST_STDLIB: &[&str] = &[
    "std", "std::alloc", "std::any", "std::arch", "std::array", "std::ascii", "std::backtrace",
    "std::borrow", "std::boxed", "std::cell", "std::char", "std::clone", "std::cmp",
    "std::collections", "std::convert", "std::default", "std::env", "std::error", "std::f32",
    "std::f64", "std::ffi", "std::fmt", "std::fs", "std::future", "std::hash", "std::hint",
    "std::i8", "std::i16", "std::i32", "std::i64", "std::i128", "std::io", "std::iter",
    "std::marker", "std::mem", "std::net", "std::num", "std::ops", "std::option", "std::os",
    "std::panic", "std::path", "std::pin", "std::prelude", "std::primitive", "std::process",
    "std::ptr", "std::rc", "std::result", "std::slice", "std::str", "std::string", "std::sync",
    "std::task", "std::thread", "std::time", "std::u8", "std::u16", "std::u32", "std::u64",
    "std::u128", "std::usize", "std::vec",

    // Core library
    "core", "alloc",
];

// ============================================================================
// Go Standard Library
// ============================================================================

/// Go standard library packages.
///
/// Source: https://pkg.go.dev/std
pub const GO_STDLIB: &[&str] = &[
    "archive/tar", "archive/zip", "bufio", "builtin", "bytes", "compress/bzip2", "compress/flate",
    "compress/gzip", "compress/lzw", "compress/zlib", "container/heap", "container/list",
    "container/ring", "context", "crypto", "crypto/aes", "crypto/cipher", "crypto/des", "crypto/dsa",
    "crypto/ecdsa", "crypto/ed25519", "crypto/elliptic", "crypto/hmac", "crypto/md5", "crypto/rand",
    "crypto/rc4", "crypto/rsa", "crypto/sha1", "crypto/sha256", "crypto/sha512", "crypto/subtle",
    "crypto/tls", "crypto/x509", "crypto/x509/pkix", "database/sql", "database/sql/driver",
    "debug/buildinfo", "debug/dwarf", "debug/elf", "debug/gosym", "debug/macho", "debug/pe",
    "debug/plan9obj", "embed", "encoding", "encoding/ascii85", "encoding/asn1", "encoding/base32",
    "encoding/base64", "encoding/binary", "encoding/csv", "encoding/gob", "encoding/hex",
    "encoding/json", "encoding/pem", "encoding/xml", "errors", "expvar", "flag", "fmt", "go/ast",
    "go/build", "go/build/constraint", "go/constant", "go/doc", "go/doc/comment", "go/format",
    "go/importer", "go/parser", "go/printer", "go/scanner", "go/token", "go/types", "hash",
    "hash/adler32", "hash/crc32", "hash/crc64", "hash/fnv", "hash/maphash", "html", "html/template",
    "image", "image/color", "image/color/palette", "image/draw", "image/gif", "image/jpeg",
    "image/png", "index/suffixarray", "io", "io/fs", "io/ioutil", "log", "log/slog", "log/syslog",
    "maps", "math", "math/big", "math/bits", "math/cmplx", "math/rand", "mime", "mime/multipart",
    "mime/quotedprintable", "net", "net/http", "net/http/cgi", "net/http/cookiejar",
    "net/http/fcgi", "net/http/httptest", "net/http/httptrace", "net/http/httputil",
    "net/http/pprof", "net/mail", "net/netip", "net/rpc", "net/rpc/jsonrpc", "net/smtp",
    "net/textproto", "net/url", "os", "os/exec", "os/signal", "os/user", "path", "path/filepath",
    "plugin", "reflect", "regexp", "regexp/syntax", "runtime", "runtime/cgo", "runtime/coverage",
    "runtime/debug", "runtime/metrics", "runtime/pprof", "runtime/trace", "slices", "sort",
    "strconv", "strings", "sync", "sync/atomic", "syscall", "testing", "testing/fstest",
    "testing/iotest", "testing/quick", "text/scanner", "text/tabwriter", "text/template",
    "text/template/parse", "time", "time/tzdata", "unicode", "unicode/utf16", "unicode/utf8",
    "unsafe",
];

// ============================================================================
// C/C++ Standard Library
// ============================================================================

/// C++ standard library headers (C++20).
///
/// Source: https://en.cppreference.com/w/cpp/header
pub const CPP_STDLIB: &[&str] = &[
    // C++ Library headers
    "algorithm", "any", "array", "atomic", "barrier", "bit", "bitset", "charconv", "chrono",
    "codecvt", "compare", "complex", "concepts", "condition_variable", "coroutine", "deque",
    "exception", "execution", "filesystem", "format", "forward_list", "fstream", "functional",
    "future", "initializer_list", "iomanip", "ios", "iosfwd", "iostream", "istream", "iterator",
    "latch", "limits", "list", "locale", "map", "memory", "memory_resource", "mutex", "new",
    "numbers", "numeric", "optional", "ostream", "queue", "random", "ranges", "ratio", "regex",
    "scoped_allocator", "semaphore", "set", "shared_mutex", "source_location", "span", "sstream",
    "stack", "stdexcept", "stop_token", "streambuf", "string", "string_view", "strstream",
    "syncstream", "system_error", "thread", "tuple", "type_traits", "typeindex", "typeinfo",
    "unordered_map", "unordered_set", "utility", "valarray", "variant", "vector", "version",

    // C Library headers
    "cassert", "cctype", "cerrno", "cfenv", "cfloat", "cinttypes", "climits", "clocale", "cmath",
    "csetjmp", "csignal", "cstdarg", "cstddef", "cstdint", "cstdio", "cstdlib", "cstring", "ctime",
    "cuchar", "cwchar", "cwctype",

    // C headers (for C compatibility)
    "assert.h", "ctype.h", "errno.h", "fenv.h", "float.h", "inttypes.h", "limits.h", "locale.h",
    "math.h", "setjmp.h", "signal.h", "stdarg.h", "stddef.h", "stdint.h", "stdio.h", "stdlib.h",
    "string.h", "time.h", "uchar.h", "wchar.h", "wctype.h",
];

// ============================================================================
// C# Standard Library
// ============================================================================

/// C# .NET standard library namespaces.
///
/// Source: https://learn.microsoft.com/en-us/dotnet/api/
pub const CSHARP_STDLIB: &[&str] = &[
    "System", "System.Collections", "System.Collections.Generic", "System.Collections.Concurrent",
    "System.Collections.Specialized", "System.ComponentModel", "System.Configuration",
    "System.Data", "System.Data.Common", "System.Data.SqlClient", "System.Diagnostics",
    "System.Drawing", "System.Globalization", "System.IO", "System.IO.Compression",
    "System.Linq", "System.Net", "System.Net.Http", "System.Net.Sockets", "System.Numerics",
    "System.Reflection", "System.Runtime", "System.Runtime.CompilerServices",
    "System.Runtime.InteropServices", "System.Runtime.Serialization", "System.Security",
    "System.Security.Cryptography", "System.Text", "System.Text.RegularExpressions",
    "System.Threading", "System.Threading.Tasks", "System.Timers", "System.Web", "System.Xml",
    "System.Xml.Linq", "System.Xml.Serialization", "Microsoft.CSharp",
];

// ============================================================================
// Ruby Standard Library
// ============================================================================

/// Ruby standard library modules.
///
/// Source: https://docs.ruby-lang.org/en/master/
pub const RUBY_STDLIB: &[&str] = &[
    "abbrev", "base64", "benchmark", "bigdecimal", "bundler", "cgi", "csv", "date", "debug",
    "delegate", "digest", "drb", "english", "erb", "etc", "fcntl", "fiddle", "fileutils", "find",
    "forwardable", "getoptlong", "io/console", "io/nonblock", "io/wait", "ipaddr", "irb", "json",
    "logger", "matrix", "monitor", "net/ftp", "net/http", "net/imap", "net/pop", "net/smtp",
    "observer", "open-uri", "open3", "openssl", "optparse", "ostruct", "pathname", "pp", "primes",
    "pstore", "psych", "racc", "rake", "rdoc", "readline", "resolv", "resolv-replace", "rinda",
    "ripper", "rss", "rubygems", "scanf", "securerandom", "set", "shellwords", "singleton",
    "socket", "stringio", "strscan", "tempfile", "test-unit", "thread", "time", "timeout",
    "tmpdir", "tracer", "tsort", "un", "uri", "weakref", "webrick", "yaml", "zlib",
];

// ============================================================================
// PHP Standard Library
// ============================================================================

/// PHP standard library functions and extensions.
///
/// Source: https://www.php.net/manual/en/
pub const PHP_STDLIB: &[&str] = &[
    "array", "ctype", "date", "datetime", "dir", "dom", "filter", "ftp", "gd", "hash", "iconv",
    "json", "libxml", "mbstring", "mysqli", "openssl", "pcre", "pdo", "phar", "reflection",
    "session", "simplexml", "soap", "sockets", "spl", "sqlite3", "standard", "xml", "xmlreader",
    "xmlwriter", "zip", "zlib",
];

// ============================================================================
// Swift Standard Library
// ============================================================================

/// Swift standard library modules.
///
/// Source: https://developer.apple.com/documentation/swift
pub const SWIFT_STDLIB: &[&str] = &[
    "Swift", "Foundation", "Dispatch", "UIKit", "AppKit", "CoreData", "CoreGraphics",
    "CoreLocation", "AVFoundation", "Combine", "SwiftUI",
];

// ============================================================================
// Kotlin Standard Library
// ============================================================================

/// Kotlin standard library packages.
///
/// Source: https://kotlinlang.org/api/latest/jvm/stdlib/
pub const KOTLIN_STDLIB: &[&str] = &[
    "kotlin", "kotlin.collections", "kotlin.comparisons", "kotlin.concurrent", "kotlin.contracts",
    "kotlin.coroutines", "kotlin.experimental", "kotlin.io", "kotlin.jvm", "kotlin.math",
    "kotlin.properties", "kotlin.ranges", "kotlin.reflect", "kotlin.sequences", "kotlin.system",
    "kotlin.text", "kotlin.time",
];

// ============================================================================
// Scala Standard Library
// ============================================================================

/// Scala standard library packages.
///
/// Source: https://www.scala-lang.org/api/current/
pub const SCALA_STDLIB: &[&str] = &[
    "scala", "scala.collection", "scala.collection.concurrent", "scala.collection.immutable",
    "scala.collection.mutable", "scala.concurrent", "scala.concurrent.duration", "scala.io",
    "scala.math", "scala.reflect", "scala.sys", "scala.util", "scala.util.matching",
    "scala.util.control",
];

// ============================================================================
// Bash/Shell Standard Library
// ============================================================================

/// Bash/Shell built-in commands and utilities.
///
/// Source: https://www.gnu.org/software/bash/manual/
pub const BASH_STDLIB: &[&str] = &[
    // Built-in commands
    "echo", "printf", "read", "cd", "pwd", "export", "set", "unset", "source", "alias", "unalias",
    "type", "declare", "local", "eval", "exec", "exit", "return", "break", "continue", "shift",
    "wait", "trap", "kill", "test", "true", "false",
    // Common utilities
    "awk", "sed", "grep", "find", "xargs", "sort", "uniq", "cut", "paste", "tr", "wc", "head",
    "tail", "cat", "tee", "diff", "comm", "join", "split", "basename", "dirname", "realpath",
    "ls", "cp", "mv", "rm", "mkdir", "rmdir", "chmod", "chown", "touch", "ln",
];

// ============================================================================
// HTML (Markup - no standard library, but common external resources)
// ============================================================================

/// HTML doesn't have a standard library. This list contains common CDN/external resources.
pub const HTML_STDLIB: &[&str] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_stdlib_detection() {
        assert!(is_stdlib_module("os", Language::Python));
        assert!(is_stdlib_module("os.path", Language::Python));
        assert!(is_stdlib_module("collections.defaultdict", Language::Python));
        assert!(is_stdlib_module("json", Language::Python));
        assert!(!is_stdlib_module("numpy", Language::Python));
        assert!(!is_stdlib_module("pandas", Language::Python));
    }

    #[test]
    fn test_javascript_stdlib_detection() {
        assert!(is_stdlib_module("fs", Language::JavaScript));
        assert!(is_stdlib_module("path", Language::JavaScript));
        assert!(is_stdlib_module("http", Language::JavaScript));
        assert!(!is_stdlib_module("express", Language::JavaScript));
        assert!(!is_stdlib_module("lodash", Language::JavaScript));
    }

    #[test]
    fn test_java_stdlib_detection() {
        assert!(is_stdlib_module("java.util", Language::Java));
        assert!(is_stdlib_module("java.util.List", Language::Java));
        assert!(is_stdlib_module("java.io.File", Language::Java));
        assert!(!is_stdlib_module("com.google.common", Language::Java));
    }

    #[test]
    fn test_rust_stdlib_detection() {
        assert!(is_stdlib_module("std", Language::Rust));
        assert!(is_stdlib_module("std::collections", Language::Rust));
        assert!(is_stdlib_module("std::io", Language::Rust));
        assert!(!is_stdlib_module("tokio", Language::Rust));
        assert!(!is_stdlib_module("serde", Language::Rust));
    }

    #[test]
    fn test_go_stdlib_detection() {
        assert!(is_stdlib_module("fmt", Language::Go));
        assert!(is_stdlib_module("net/http", Language::Go));
        assert!(is_stdlib_module("encoding/json", Language::Go));
        assert!(!is_stdlib_module("github.com/gin-gonic/gin", Language::Go));
    }
}
