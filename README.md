# overflask
overflask is an esoteric programming language

## Layer 3
The byte-array.
## Layer 2
The stack
## Layer 1
Layer 1 is where the code actually executes. It appears to be a register-based virtual machine. 
### Register table
There are 16 registers, here they are
|Register Number|Description|
|-|-|
|0-12|Registers that do nothing! There is no default "calling convention" (ew)|
|13|Points to the top of the stack|
|14|Holds how many bytes you have ~~EATEN~~ borrowed in the current function|
|15|Stores the memory address of the current instruction|
### Instruction Table
|Instruction Number|Description|Arguments|
|-|-|-|
|00|Does nothing|None|
|01|Clones a register to another|
