OUTPUT_ARCH(m68k)
ENTRY(_start)
SECTIONS { . = 0x2400; .text : { *(.start) *(.text*) *(.rodata*) . = ALIGN(4); } .data : { *(.data*) . = ALIGN(4); } .bss : { __bss_start = .; *(.bss*) *(COMMON) . = ALIGN(16); _end = .; } /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) } }
