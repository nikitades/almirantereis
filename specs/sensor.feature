Feature: Sensor availability
  A metric can be temporarily unavailable, or Home Assistant can be unreachable.

  Background:
    Given it is 10:00 in Lisbon

  @SENS-001
  Scenario: The first reading after start notifies if something is already bad
    Given the sensor reads co2=1700 pm25=5 pm10=10 humidity=50
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟢 → 🔴"

  @SENS-002
  Scenario: A missing metric is shown as no data
    Given the sensor reads co2=600 pm25=5 humidity=50
    When the chat sends "/now"
    Then the message contains "⚪ PM10 — нет данных"
    And the message contains "🟢 CO₂ — 600 ppm"

  @SENS-003
  Scenario: A metric that drops out and comes back does not re-notify
    Given the sensor reads co2=1100 pm25=5 pm10=10 humidity=50
    And the reading has held for 5 minutes
    And the sensor reads co2=unavailable
    And the bot has polled the sensor
    And the sensor reads co2=1100
    When the bot polls the sensor
    Then the chat receives no messages

  @SENS-004
  Scenario: An unreachable sensor is quiet and keeps the state
    Given the sensor reads co2=1100 pm25=5 pm10=10 humidity=50
    And the reading has held for 5 minutes
    And the sensor is unreachable
    And the bot has polled the sensor
    And the sensor reads co2=1100 pm25=5 pm10=10 humidity=50
    When the bot polls the sensor
    Then the chat receives no messages

  @SENS-005
  Scenario: /now reports an unreachable sensor
    Given the sensor is unreachable
    When the chat sends "/now"
    Then the chat receives 1 message
    And the message contains "⚠️ Не удалось выполнить /now"
