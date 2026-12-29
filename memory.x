MEMORY
{
  /* Klink: retain SoftDevice, ZMK settings and bootloader.
     RMK settings 0xE4000..0xEA000, below the Klink UF2 limit. */
  FLASH : ORIGIN = 0x26000, LENGTH = 0xBE000
  RAM : ORIGIN = 0x20000008, LENGTH = 255K
}
