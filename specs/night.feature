Feature: Quiet hours
  No notifications from 00:00 to 08:00 Lisbon time.
  Whatever was held back is posted once at 08:00, if anything is still not green.

  Background:
    Given it is 23:00 in Lisbon
    And the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And the bot has polled the sensor

  @NIGHT-001
  Scenario: Worsening at night is quiet
    Given 90 minutes have passed
    And the sensor reads co2=2500
    When the bot polls the sensor
    Then the chat receives no messages

  @NIGHT-002
  Scenario: Worsening just before midnight still notifies
    Given 59 minutes have passed
    And the sensor reads co2=1100
    When the bot polls the sensor
    Then the chat receives 1 message

  @NIGHT-003
  Scenario: A night-time worsening is posted once at 08:00
    Given 90 minutes have passed
    And the sensor reads co2=1100
    And the bot has polled the sensor
    When 449 minutes pass
    Then the chat receives no messages
    When 1 minute passes
    Then the chat receives 1 message
    And the message contains "🌅 Ночью показатели ухудшились"
    And the message contains "🟡 CO₂ — 1100 ppm"
    And the message contains "💨 Стоит сделать интенсивное проветривание 10 минут"
    And the message contains "🕒 08:00"

  @NIGHT-004
  Scenario: Nothing is posted at 08:00 if it recovered during the night
    Given 90 minutes have passed
    And the sensor reads co2=1100
    And the bot has polled the sensor
    And 60 minutes have passed
    And the sensor reads co2=600
    And the bot has polled the sensor
    When 8 hours pass
    Then the chat receives no messages

  @NIGHT-005
  Scenario: A reminder due at night is posted once at 08:00
    Given the sensor reads co2=1100
    And the bot has polled the sensor
    When 540 minutes pass
    Then the chat receives 1 message
    And the message contains "⏰ Не в норме уже 4 ч"
