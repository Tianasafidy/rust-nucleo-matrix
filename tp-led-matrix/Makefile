CARGO := cargo

all: run 

clip: 
	$(CARGO) clippy

format: clip  
	$(CARGO) fmt

build: format 
	$(CARGO) build --release

# run in release mode
run: format
	$(CARGO) run --release

jlink:
	./Jlink.sh

send_bin: serial_connect
	cat many_ff.bin > /dev/ttyACM0

serial_connect: 
	./serial_connect.sh

clean: 
	rm -f *.lock
	cargo clean