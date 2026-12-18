# Langsagna
Langsagna is an esoteric programming language, that is designed to be quite DEEP and hard to edit.
It's tape based (like BrainF\*\*k), stack based (like Chef) AND register based, so it's SUPER BASED!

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
|111|Wakes up Layer 2 at the byte pointed at, moving BACKWARDS|

No one talks about where 011, 101 and 110 went
## Layer 2
Layer 2 is like a stack-based virtual machine, except its only purpose is to write code for Layer 1. See where this is going?
Oh, and also the stack is only 7 bytes.
### Instructions
The things in the instructions like opcodes and bytes are read forward, but the individual instructions are arranged BACKWARDS to compliment Layer 3.

## Layer 1
Layer 1 is where the code actually executes. It appears to be a register-based virtual machine.
Oh, and also it can only handle 2<sup>64</sup>/8 instructions and will break on future >64-bit computers.
### Register table
There are 7 registers, they are addressed with a tribit. Here they are
|Register Number|Description|
|-|-|
|0-5|Registers that do nothing! Btw recursion is a luxury that YOU have to implement|
|6|Stores the memory address of the current instruction|

Register number 7 is not a register
### Bit Size
Bit sizes are identifiers saying how much an instruction should take or put.
For example. the dereference and store instructions need them. They are represented with 2 bits, here is the table
|Bit Size Number|Size|
|-|-|
|0|8 bit|
|1|16 bit|
|2|32 bit|
|3|64 bit|
### Instruction Table
Each instruction is 8 bits
|Instruction Number|Description|Width (bits)|
|-|-|-|
|00|Does nothing|8|
|01|Clones a register to another|8 + 3 + 3 = 14|
|02|***Something*** nibbling|8 + nibble = 12|
|03|Moves an immediate byte into a register|8 + 8 + 3 = 19|
|04|Moves an immediate word into a register|8 + 16 + 3 = 27|
|05|Moves an immediate dword into a register|8 + 32 + 3 = 43|
|06|Moves an immediate qword into a register|8 + 64 + 3 = 75|
|07|Moves an immediate float into a register|8 + 32 + 3 = 43|
|08|Adds the first register into the second register|8 + 3 + 3 = 14|
|09|Adds the first register into the second register (float edition)|8 + 3 + 3 = 14|
|10|Jumps to the bit count provided (because instructions don't align with bytes)|8 + 64 = 72|
|11|Dereferences the given register (first argument is a Bit size) and puts the value into it|8 + 2 + 3 = 13|
|12|Stores a register (arg 2) in the memory address in another register (arg 3), arg 1 is the Bit size|8 + 2 + 3 + 3 = 16|
|13|Pushes a register (arg 2) onto the stack, with a Bit size in arg 1|8 + 2 + 3 = 13|
|14|Pops the stack into a register (arg 2), with a Bit size in arg 1|8 + 2 + 3 = 13|


### A Table
All somethings here are measured with a nibble (4 bits)
|Number|Description|
|-|-|
|0|Exits with the number in (register) 2|
|1|Allocates the number of bytes in 2 and places the pointer address in 2|
|2|Prints the address in 2, with the number of bytes in 3|
|3|Writes input to the address in 2, with the number of bytes in 3|
|4|Frees the pointer address in 2|

## Caveats
The thing only works on architectures up to 64 bits. Any more and it implodes

## LICENSE
JSON license, because this **THING** should be used for Good, not Evil