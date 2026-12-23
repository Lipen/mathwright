project('mathwright_cpp_smoke', 'cpp',
  default_options: ['cpp_std=c++17', 'warning_level=2'])

mathwright_root = get_option('mathwright_root')
cpp = meson.get_compiler('cpp')
fs = import('fs')
deps = [dependency('threads')]

if mathwright_root != ''
  include_paths = [mathwright_root / 'include']
  if fs.is_dir(mathwright_root / 'cpp' / 'include')
    include_paths += mathwright_root / 'cpp' / 'include'
  endif
  include = include_directories(include_paths)
  lib_dirs = []
  foreach candidate: ['lib', 'lib64', 'bin']
    lib_dirs += mathwright_root / candidate
  endforeach
  mathwright_dep = declare_dependency(
    include_directories: include,
    dependencies: [cpp.find_library('mathwright_ffi', dirs: lib_dirs, required: true)],
  )
else
  mathwright_dep = dependency('mathwright', method: 'pkg-config', required: true)
endif

deps += mathwright_dep
if host_machine.system() == 'linux' or host_machine.system() == 'ohos'
  deps += cpp.find_library('m')
  deps += cpp.find_library('dl')
endif

executable('mathwright_cpp_smoke', 'main.cpp',
  dependencies: deps,
  install: false,
)
