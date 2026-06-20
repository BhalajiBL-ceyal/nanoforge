# Troubleshooting Guide

## Common Issues and Solutions

### Serial Port Issues

#### "Failed to open: Permission denied" (Linux)

**Problem**: User doesn't have permission to access serial ports

**Solution**:
```bash
# Add user to dialout group
sudo usermod -a -G dialout $USER

# Log out and back in (or restart)
newgrp dialout
```

#### "Port not detected automatically"

**Problem**: Arduino board not appearing in port list

**Solution**:
```bash
# Check if board is connected
lsusb  # Linux
# or Device Manager (Windows)
# or System Report (macOS)

# Check Arduino CLI
arduino-cli board list

# Manually select port from dropdown
# Try different USB port (test with different cable)
# Update USB drivers
```

#### "Serial connection keeps dropping"

**Problem**: Serial monitor disconnects randomly

**Solution**:
1. Disable auto-reconnect if unstable
2. Check USB cable quality
3. Try different USB port
4. Reduce baud rate (e.g., from 115200 to 57600)
5. Check for power supply issues

### Arduino CLI Issues

#### "Arduino CLI not found"

**Problem**: Application reports Arduino CLI unavailable

**Solution**:
```bash
# Verify installation
which arduino-cli
arduino-cli version

# If not found, install:
# Windows: winget install ArduinoSA.ArduinoCLI
# macOS: brew install arduino-cli
# Linux: curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | sh

# Add to PATH environment variable
export PATH=$PATH:/path/to/arduino-cli
```

#### "Core not installed"

**Problem**: Build fails with "core not installed"

**Solution**:
```bash
# Install the required core
arduino-cli core install arduino:mbed_nano

# Verify installation
arduino-cli core list

# Update index first if needed
arduino-cli core update-index
```

#### "Cannot compile: Unknown FQBN"

**Problem**: Selected board FQBN is invalid

**Solution**:
1. Click "Refresh" button to rescan
2. Select a different board from dropdown
3. Verify Arduino CLI: `arduino-cli board list`
4. Reinstall board core

### Compilation Errors

#### "fatal error: Wire.h: No such file or directory"

**Problem**: Required library not installed

**Solution**:
```bash
# Check if library is installed
arduino-cli lib list | grep Wire

# Install missing library
arduino-cli lib install "Arduino Nano 33 BLE Sense"

# Or use NanoForge's library installer:
# 1. Go to Console
# 2. Look for suggested libraries message
# 3. Check suggested library checkbox
# 4. Install
```

#### "Compilation successful but upload fails"

**Problem**: Compile works but firmware upload fails

**Solution**:
1. Check board is still connected
2. Verify port selection is correct
3. Close other serial monitor instances
4. Try "Compile" then "Upload" separately
5. Check Arduino CLI permissions

#### "Invalid pointer used with 'free'"

**Problem**: Memory corruption error

**Solution**:
1. Reduce global variable allocations
2. Check for buffer overflows
3. Simplify code and rebuild
4. Update Arduino CLI: `arduino-cli version`

### Build Issues

#### "Compilation timeout"

**Problem**: Compilation takes very long or hangs

**Solution**:
1. Close other applications to free memory
2. Check disk space: `df -h` (Linux/macOS) or Disk Management (Windows)
3. Clean build cache: `cargo clean` (for NanoForge development)
4. Try restarting the application
5. Check for infinite loops in Arduino code

#### "Out of memory during compilation"

**Problem**: Insufficient RAM during build

**Solution**:
1. Close unnecessary applications
2. Increase swap space (Linux):
   ```bash
   # Create 2GB swap file
   sudo fallocate -l 2G /swapfile
   sudo chmod 600 /swapfile
   sudo mkswap /swapfile
   sudo swapon /swapfile
   ```
3. Use Arduino CLI with memory limits

### UI/Application Issues

#### "Application crashes on startup"

**Problem**: NanoForge crashes immediately

**Solution**:
```bash
# Try running with debug output
RUST_LOG=debug /path/to/nanoforge

# Check for missing dependencies
# Linux: ldd nanoforge
# macOS: otool -L nanoforge

# Reinstall if corrupted:
rm -rf target/
cargo build --release
```

#### "Serial monitor shows garbage text"

**Problem**: Corrupted characters in serial output

**Solution**:
1. Verify baud rate matches Arduino sketch
2. Common Arduino baudrate: 115200
3. Check serial.begin(115200) in Arduino code
4. Try different baud rate in dropdown
5. Check USB cable (if damaged, causes noise)

#### "Plot is not updating"

**Problem**: Graph shows no data

**Solution**:
1. Verify Arduino is sending data in correct format
2. Format should be: `value1,value2,value3,value4` (4 values)
3. Check "Sensor" mode is selected (not "Raw")
4. Verify serial monitor shows data first
5. Enable "Plot Frozen" to check for freezing

#### "Export CSV fails"

**Problem**: Cannot save data to CSV

**Solution**:
1. Check write permissions to Documents folder
2. Verify sufficient disk space
3. Close the CSV file if open in Excel
4. Try different filename
5. Check for special characters in filename

### AI/ML Issues

#### "Model training produces zero scores"

**Problem**: Anomaly detector always shows 0% or 100%

**Solution**:
1. Record at least 100 sensor samples for baseline
2. Ensure sensor data varies (not constant values)
3. Check baseline model is loaded: Status bar should show model name
4. Train new baseline: Record dataset → Train Baseline
5. Verify training completed successfully

#### "Model file not found"

**Problem**: Cannot load pre-trained model

**Solution**:
1. Verify model path: usually `nanoforge_models/baseline_model.json`
2. Check file exists: `ls nanoforge_models/`
3. Verify file format is valid JSON
4. Train new model: Record dataset → Train
5. Manually place model in correct directory

#### "Feature extraction not working"

**Problem**: Features show all zeros

**Solution**:
1. Verify sensor data is being received
2. Check serial monitor for values
3. Ensure 128+ samples in window before computing
4. Verify sensor parsing: format should be `x,y,z,magnitude`
5. Restart application to reset feature buffer

### Performance Issues

#### "Application is slow/laggy"

**Problem**: UI not responsive, plots updating slowly

**Solution**:
1. Close other applications to free RAM
2. Reduce baud rate (less data = less processing)
3. Pause plotting if not needed
4. Reduce sample history: Modify `MAX_SAMPLES` in plotter.rs
5. Check for resource-heavy Arduino code

#### "High CPU usage when idle"

**Problem**: CPU spinning at 50%+ when nothing happening

**Solution**:
1. Disable auto-reconnect if not needed
2. Pause serial monitor if not reading
3. Close unused plots
4. Update to latest NanoForge version
5. Report issue with RUST_LOG=trace output

#### "Memory usage keeps growing"

**Problem**: RAM usage increases over time

**Solution**:
1. Pause data logging if recording for hours
2. Clear plots periodically
3. Limit auto-reconnect timeout
4. Reduce plot buffer size
5. Restart application if needed for long sessions

### Data Logging Issues

#### "CSV file is empty or truncated"

**Problem**: Exported data file has no or few samples

**Solution**:
1. Verify data was logged during recording
2. Check "Recording" indicator was active
3. Verify duration was long enough
4. Check free disk space
5. Try exporting again
6. Check file wasn't overwritten

#### "Timestamps are incorrect"

**Problem**: Time values don't match elapsed time

**Solution**:
1. Timing starts from when recording began
2. Timestamps are in seconds (floating point)
3. Check system clock is correct
4. Verify no sleep/hibernation during recording

### Cross-Platform Issues

#### Linux: "libudev not found"

**Problem**: Cannot compile NanoForge on Linux

**Solution**:
```bash
# Ubuntu/Debian
sudo apt-get install libudev-dev

# Fedora/RHEL
sudo dnf install udev-devel
```

#### macOS: "Code signature invalid"

**Problem**: Cannot run downloaded binary on macOS

**Solution**:
```bash
# Remove quarantine flag
xattr -d com.apple.quarantine /path/to/nanoforge

# Or open in Finder and right-click → Open
```

#### Windows: "Missing VCRUNTIME DLL"

**Problem**: Application won't start on Windows

**Solution**:
1. Install Visual C++ Redistributable
2. Download from Microsoft website
3. Or use installer version of NanoForge

### Connectivity Issues

#### "Cannot reach Arduino CLI"

**Problem**: Subprocess communication fails

**Solution**:
1. Verify Arduino CLI is in PATH
2. Test manually: `arduino-cli version`
3. Check process permissions
4. Restart application
5. Reinstall Arduino CLI

#### "Upload fails after compilation succeeds"

**Problem**: Build works but flash doesn't complete

**Solution**:
1. Verify port is correct
2. Unplug and replug Arduino
3. Try uploading again
4. Check for serial monitor in other applications
5. Use `Hold Reset` before upload (some boards require this)

## Getting Help

### Before Reporting

1. Update to latest version
2. Check this troubleshooting guide
3. Search existing GitHub issues
4. Try on different hardware/OS if possible

### Reporting an Issue

Include:
- Operating system and version
- NanoForge version (`Help → About`)
- Arduino board model
- Steps to reproduce
- Expected vs actual behavior
- Console output or error messages
- Attach minimal reproduction sketch

Visit: https://github.com/nanoforge/nanoforge/issues

### Debug Mode

For more detailed information:

```bash
# Maximum logging
RUST_LOG=trace nanoforge 2>&1 | tee debug.log

# Save output to file for bug report
```

## Diagnostic Checklist

- [ ] NanoForge version updated?
- [ ] Arduino CLI installed and working?
- [ ] Arduino board detected by system?
- [ ] Correct baud rate selected?
- [ ] Arduino core installed?
- [ ] USB cable working (test with Arduino IDE)?
- [ ] Port permissions correct?
- [ ] Sufficient disk space?
- [ ] No conflicting serial applications?
- [ ] Latest Arduino sketch compiles OK?

For additional help, see [README.md](../README.md) FAQ section.
