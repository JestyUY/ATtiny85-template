@echo off
C:\avr\avr8-gnu-toolchain-win32_x86_64\bin\avr-objcopy.exe -O ihex -R .eeprom %1 %1.hex
C:\avr\avrdude-v8.1-windows-x64\avrdude.exe -c usbtiny -p attiny85 -U flash:w:%1.hex:i
