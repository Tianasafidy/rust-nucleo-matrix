CARGO := cargo

all: build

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

clean: 
	rm -f *.lock
	rm -rf target

