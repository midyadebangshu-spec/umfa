# Umfa Calculator

Screen in QML (`gui/qml`), the calculator itself in Rust (`core`). Finished sums
stay on a tape above the one being typed; click an answer to use it again. The
tape is not saved. Five modes, on one switch:

- **Basic:** sums, brackets, percent.
- **Advanced:** adds sin, cos, tan, roots, logarithms, powers, factorial, π and e.
- **Finance:** loan payment, monthly savings, compound interest, tax, discount.
- **Programming:** HEX, DEC, OCT and BIN side by side, AND OR XOR NOT, shifts,
  mod, and 8 to 64 bits.
- **Converter:** length, weight, temperature, area, volume, speed, time and data.
  No currencies, whose rates would have to be fetched.

    ./preview.sh [light|dark]

Keys: digits and `+ - * / ^ % ! ( )`, Enter for the answer, Backspace, Escape to
clear, `p` for π, Ctrl+C to copy the answer and Ctrl+V to paste a sum.

In the ISO build, beside KDE's KCalc; not tried in Plasma.
