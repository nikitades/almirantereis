Feature: History chart
  Every poll is stored. /now answers with a picture of the last 24 hours of every metric
  (level zones drawn from the configured thresholds), captioned with the current measurements.
  Pictures come in 3 styles that take turns.

  Background:
    Given it is 10:00 in Lisbon

  @HIST-001
  Scenario: /now posts the 24-hour chart captioned with the current measurements
    Given the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And 12 hours have passed
    And the sensor reads co2=1100
    And 12 hours have passed
    When the chat sends "/now"
    Then the chat receives a picture
    And the picture is 1280×1280 pixels
    And the caption is:
      """
      📊 Измерения

      🟡 CO₂ — 1100 ppm

      🟢 PM2.5 — 5 µg/m³

      🟢 PM10 — 10 µg/m³

      🟢 Влажность — 50 %

      🕒 10:00
      """

  @HIST-002
  Scenario: Before anything was stored /now posts the measurements without a picture
    Given the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    When the chat sends "/now"
    Then the chat receives 1 message
    And the message has no picture
    And the message contains "🟢 CO₂ — 600 ppm"

  @HIST-003
  Scenario: Picture styles take turns
    Given the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And 1 hour has passed
    When the chat sends "/now" 4 times
    Then the chat receives 4 pictures
    And pictures 1, 2 and 3 are all different
    And picture 4 is the same as picture 1

  @HIST-004
  Scenario: /now with the chart works during quiet hours
    Given the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And 15 hours have passed
    When the chat sends "/now"
    Then the chat receives a picture
    And the caption contains "🕒 01:00"

  @HIST-005
  Scenario: An unreachable sensor still fails /now even with stored history
    Given the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And 1 hour has passed
    And the sensor is unreachable
    When the chat sends "/now"
    Then the chat receives 1 message
    And the message contains "⚠️ Не удалось выполнить /now"
