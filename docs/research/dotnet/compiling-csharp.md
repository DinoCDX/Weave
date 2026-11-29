# Compiling C# to native code: what exists, what it would take

## The question

Can C# be compiled to C or Rust, the way Unity compiles its scripts to C++? The short answer: Unity's path (C# to IL to C++) is real and shipping; a C# to Rust compiler does not exist in a production form that we could use; and a C# to C path would be a new backend we would have to build.

## Unity's path: IL2CPP (checked)

Unity's documentation (**checked**, the Unity 6 manual on the IL2CPP introduction) describes the build steps:

1. The Roslyn C# compiler compiles the application's C# and package code to .NET assemblies (managed IL).
2. Unity applies managed-code stripping, which removes unused code and can reduce size significantly.
3. The IL2CPP back end converts all managed assemblies into standard C++ code.
4. The platform's C++ compiler builds the generated C++ with the IL2CPP runtime.
5. Unity packages the result as an executable, a DLL, or the platform's application format.

Two points from the same documentation matter for us. Cross-compilation is generally not supported: a Windows player is built on Windows, a macOS player on macOS, with a Linux cross-compiler as the exception (**checked**). And build times are long, because the C++ is large (**checked**). IL2CPP is the reason Unity works on platforms that forbid JIT, such as iOS (**checked**: "just-in-time compilation, such as iOS").

Unity emits C++, not C, and not Rust. The generated code uses Unity's own runtime for the managed object model, garbage collection, and reflection.

## .NET's native path: NativeAOT (checked)

Microsoft's NativeAOT compiles IL to native machine code at publish time, with no JIT and no runtime installation (**checked**, the Native AOT documentation). It is a whole-program compiler that reuses the .NET compiler stack: C# to IL, then the AOT compiler to native objects, then the system linker (**checked**, the .NET runtime repository and the Native AOT overview). It emits native binaries, not C source. Its limitations are the ones that matter for scripting: no dynamic loading of assemblies (`Assembly.LoadFile`), no runtime code generation (`System.Reflection.Emit`), and a trimmed reflection surface (**checked**).

For WeaveEngineX, NativeAOT is the realistic shipping path for C# (see `runtime-design.md` and `plan.md`): it removes the runtime requirement and the JIT restriction, and it leaves the source unchanged. It does not produce C or Rust.

## C# to Rust: nothing usable found

A search for C#-to-Rust or IL-to-Rust compilers found two projects, both running the other way:

- **rustc_codegen_clr** (**checked**): a Rust compiler backend that targets .NET IL and C. It turns Rust into .NET assemblies or C source. It is experimental, with GCC and Clang support described as regular tests (its README).
- **Rustlyn** (**checked**): translates Rust LLVM bitcode into .NET assemblies. Experimental, with translation, IL emission, and packaging described in its README.

A decompiler, backtrip, turns .NET IL back into C# or IL listings (**checked**, docs.rs). It is the reverse of what we need, but it is a useful test tool: decompiling our compiled output would let us check what the translator produced.

No project found translates C# source or IL into idiomatic Rust. A translator to Rust would have to map the .NET object model (classes, interfaces, generics, exceptions, garbage collection, reflection) onto Rust's ownership model, which is a different design problem (*memory*; that mapping is the central difficulty of any such tool).

## What a C# to C backend would take

If we wanted C output (as rustc_codegen_clr does for Rust), the work is an IL-to-C backend. The pieces, from the least to the most difficult:

1. **IL reader.** The ECMA-335 instruction set. Stack-based IL maps to C with explicit temporaries; a few hundred opcodes (*memory*; the ECMA-335 standard).
2. **Type layout.** Classes and structs with fixed layout, vtables for virtual calls and interfaces, generics instantiated per use (*memory*).
3. **Exceptions.** IL exceptions with try, catch, finally, and filter blocks. C has no exceptions; the backend maps them to setjmp and longjmp, to explicit error returns, or to a runtime with unwinding tables (*memory*; a serious design choice with performance and correctness consequences).
4. **Garbage collection.** The managed heap needs a collector. Either we keep the .NET GC (which requires the .NET runtime, so this is not a C-only output) or we write a collector in C (a large project; *memory*).
5. **Reflection and attributes.** Reflection needs metadata at run time. Our registry (`weave-loom`) already plays this role for engine types, but arbitrary C# reflection would need full metadata (*memory*).
6. **Standard library.** The base class library is large. A subset (strings, collections, math) would be reimplemented in C or in our runtime.
7. **Threading and async.** Tasks and async state machines are compiler-generated classes; they need the same runtime support.

Estimate, from the size of comparable efforts (*memory*, rough): a usable IL-to-C backend for a subset of C# that covers our scripts is a multi-month project for a small team, and matching the .NET base library is far larger. The IL2CPP team had the whole Unity runtime behind it.

## Recommendation

1. **Shipping C#: NativeAOT**, with the restrictions above. It is the supported Microsoft path and needs no backend of our own.
2. **Development C#: JIT hosting** with `hostfxr` (`hosting.md`), with hot reload.
3. **C output: not planned.** It would duplicate NativeAOT's work for a worse result unless a specific platform forbids NativeAOT. Revisit only if such a platform appears and a measurement shows NativeAOT cannot run there.
4. **Rust output from C#: not planned.** No usable tool exists, and the design mapping is the hardest part.

## What we take

1. The IL2CPP structure as the model for a future backend: IL in, a managed-free output, the platform compiler last.
2. Cross-compilation policy: build each target on its own platform, as Unity does, unless a Linux cross-compiler is verified.
3. A decompiler round-trip check on any compiled output (backtrip-style), as a test.
