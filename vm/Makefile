CARGO := cargo

all: test 

clip: 
	$(CARGO) clippy

format: clip  
	$(CARGO) fmt

# debug build and manually execute fibo
build: format 
	$(CARGO) build 

# run in release mode
run: clip format
	$(CARGO) run 

test: build
	$(CARGO) test 

clean: 
	rm -f *.lock
	cargo clean
