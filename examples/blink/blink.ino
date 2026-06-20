// Blink Example — Arduino Nano 33 BLE Sense Rev2
// This sketch blinks the built-in LED and prints to Serial.
// Use this to test NanoForge compile + upload.

void setup() {
    Serial.begin(115200);
    while (!Serial);

    Serial.println("=== NanoForge Blink Test ===");
    Serial.println("Board: Arduino Nano 33 BLE Sense Rev2");

    pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
    digitalWrite(LED_BUILTIN, HIGH);
    Serial.println("LED: ON");
    delay(500);

    digitalWrite(LED_BUILTIN, LOW);
    Serial.println("LED: OFF");
    delay(500);
}
