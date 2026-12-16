# overflask
overflask is an esoteric programming language, that is designed to be quite nested and hard to edit.

## Layer 3
Layer 3 looks kinda like BrainF\*\*k, but its only purpose is to write code for Layer 2.
### Instruction Table
Each instruction is stored with a tribit (yes, 3 bits), so there is a limit of 8 instructions.
Since they are stored in tribits, they don't align properly with hexadecimal. You're welcome
|Instruction Number|Description|
|-|-|
|000|Moves the byte pointer left|
|001|Sets everything back to 0 and resets the byte pointer|
|010|Moves the byte pointer right|
|100|Writes 1 byte into the byte pointed at|
|111|Wakes up Layer 2 at the byte pointed at|

No one talks about where 011, 101 and 110 went
## Layer 2
Layer 2 is like a stack-based virtual machine, except its only purpose is to write code for Layer 1. See where this is going?
Oh, and also the stack is only 7 bytes
## Layer 1
Layer 1 is where the code actually executes. It appears to be a register-based virtual machine. 
### Register table
There are 16 registers, they are addressed with a nibble (4). Here they are
|Register Number|Description|
|-|-|
|0-e|Registers that do nothing! Recursion is a luxury that YOU have to implement, also there is no "calling convention" (ew)|
|f|Stores the memory address of the current instruction|
### Instruction Table
|Instruction Number|Description|Width (bytes)|
|-|-|-|
|00|Does nothing|1|
|01|Clones a register to another|2|
## LICENSE
JSON license
