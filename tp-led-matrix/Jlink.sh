#!/bin/bash

# Launch the JLink GDB server
gnome-terminal -- bash -c "JLinkGDBServer -device STM32L475VG"

# sleep for 3 second
sleep 3s

# Launch the JLink client
gnome-terminal -- bash -c "JLinkRTTClient"
