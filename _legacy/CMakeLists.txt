cmake_minimum_required(VERSION 3.20)
project(IcarusDevKit
    VERSION 0.1.0
    LANGUAGES C CXX
    DESCRIPTION "In-process DLL helper for Icarus mod testing")

# ---------------------------------------------------------------------------
# Global compile settings
# ---------------------------------------------------------------------------
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

if(NOT WIN32)
    message(FATAL_ERROR "IcarusDevKit only targets Windows x64.")
endif()

if(NOT CMAKE_SIZEOF_VOID_P EQUAL 8)
    message(FATAL_ERROR "IcarusDevKit must be built as x64.")
endif()

# Treat warnings seriously and use static CRT so the DLL has no runtime DLL
# dependencies the game might not provide.
if(MSVC)
    add_compile_options(/W4 /permissive- /utf-8 /Zc:__cplusplus)
    add_compile_definitions(
        WIN32_LEAN_AND_MEAN
        NOMINMAX
        _CRT_SECURE_NO_WARNINGS
        UNICODE _UNICODE)
    # Dynamic CRT (/MD) — Icarus already loads MSVCP140 / VCRUNTIME140 /
    # ucrtbase, so sharing the same runtime avoids the dual-CRT issues that
    # /MT causes when our DLL is hosted inside a UE4 process.
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreadedDLL$<$<CONFIG:Debug>:Debug>")
endif()

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
include(${CMAKE_CURRENT_SOURCE_DIR}/cmake/IcarusPaths.cmake)

# ---------------------------------------------------------------------------
# Vendored deps
# ---------------------------------------------------------------------------
# MinHook 1.3.3 — BSD-2 — vendored as source under extern/minhook/
add_library(minhook STATIC
    extern/minhook/src/buffer.c
    extern/minhook/src/hook.c
    extern/minhook/src/trampoline.c
    extern/minhook/src/hde/hde64.c
    extern/minhook/src/hde/hde32.c
)
target_include_directories(minhook PUBLIC extern/minhook/include)
# MinHook is C — silence the warnings on someone else's source
if(MSVC)
    target_compile_options(minhook PRIVATE /W0)
endif()

# Dear ImGui v1.91.5 — MIT — vendored as source under extern/imgui/
add_library(imgui STATIC
    extern/imgui/imgui.cpp
    extern/imgui/imgui_draw.cpp
    extern/imgui/imgui_tables.cpp
    extern/imgui/imgui_widgets.cpp
    extern/imgui/backends/imgui_impl_dx11.cpp
    extern/imgui/backends/imgui_impl_win32.cpp
)
target_include_directories(imgui PUBLIC
    extern/imgui
    extern/imgui/backends
)
# We deliberately do NOT link system dxgi.lib here — our own DLL is named
# dxgi.dll and the linker emits dxgi.lib as our import library, which
# collides with the system input lib. We don't need it: ImGui's DX11
# backend only touches ID3D11Device/Context, and we read IDXGISwapChain
# via its vtable in ImGuiOverlay.cpp without needing the import lib.
target_link_libraries(imgui PUBLIC d3d11)
if(MSVC)
    target_compile_options(imgui PRIVATE /W0)
endif()

# ---------------------------------------------------------------------------
# IcarusDevKit DLL
# ---------------------------------------------------------------------------
set(DEVKIT_SOURCES
    src/core/DllMain.cpp
    src/core/Proxy_dxgi.cpp
    src/core/Logger.cpp
    src/core/EacGate.cpp
    src/core/Bookmarks.cpp
    src/ue4/PdbLoader.cpp
    src/ue4/Symbols.cpp
    src/ue4/UObjectIterator.cpp
    src/core/MemPatch.cpp
    src/hooks/HookManager.cpp
    src/hooks/Hook_Inventory.cpp
    src/hooks/Hook_Cheats.cpp
    src/hooks/Patch_Cheats.cpp
    src/ui/ImGuiOverlay.cpp
    src/ui/ESP.cpp
    src/commands/CommandRegistry.cpp
    src/commands/Cmd_Player.cpp
    src/commands/Cmd_Dev.cpp
    src/commands/Cmd_Cheats.cpp
    src/input/HotkeyInput.cpp
)

add_library(IcarusDevKit SHARED ${DEVKIT_SOURCES})

target_include_directories(IcarusDevKit PRIVATE src)

target_link_libraries(IcarusDevKit PRIVATE
    psapi    # EnumProcessModules for EAC gate
    minhook  # Function hooking — Phase 2+
    imgui    # Phase 6 overlay (transitively pulls d3d11)
    # NB: do NOT add `dxgi` here — our import lib is named dxgi.lib (for
    # the proxy DLL) and would collide. IDXGISwapChain is consumed via
    # vtable reads, no import lib needed.
)

# Disable incremental linking so the export table is clean (no @ILT thunks).
target_link_options(IcarusDevKit PRIVATE
    /INCREMENTAL:NO
)

# The DLL must be named dxgi.dll so the loader picks it up from the game's
# Binaries\Win64 directory ahead of C:\Windows\System32\dxgi.dll.
set_target_properties(IcarusDevKit PROPERTIES
    OUTPUT_NAME "dxgi"
    PREFIX ""
    SUFFIX ".dll"
)

# ---------------------------------------------------------------------------
# Post-build: copy dxgi.dll + .pdb into the game folder
# ---------------------------------------------------------------------------
include(${CMAKE_CURRENT_SOURCE_DIR}/cmake/CopyToGame.cmake)
icarus_devkit_install_postbuild(IcarusDevKit)
