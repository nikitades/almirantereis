Feature: Quiet hours
  No notifications from 00:00 to 08:00 Lisbon time.
  Whatever was held back is posted once at 08:00: the worsening or reminder if anything
  is still not green, or the all-clear if a reported problem went away during the night.

  Background:
    Given it is 23:00 in Lisbon
    And the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And the bot has polled the sensor

  @NIGHT-001
  Scenario: Worsening at night is quiet
    Given 90 minutes have passed
    And the sensor reads co2=2500
    When the reading holds for 5 minutes
    Then the chat receives no messages

  @NIGHT-002
  Scenario: Worsening just before midnight still notifies
    Given 54 minutes have passed
    And the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "🕒 23:59"

  @NIGHT-003
  Scenario: A night-time worsening is posted once at 08:00
    Given 90 minutes have passed
    And the sensor reads co2=1100
    And the reading has held for 5 minutes
    When 444 minutes pass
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
    And the reading has held for 5 minutes
    And 60 minutes have passed
    And the sensor reads co2=600
    And the reading has held for 5 minutes
    When 8 hours pass
    Then the chat receives no messages

  @NIGHT-005
  Scenario: A reminder due at night is posted once at 08:00
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    When 540 minutes pass
    Then the chat receives 1 message
    And the message contains "⏰ Не в норме уже 4 ч"

  @NIGHT-006
  Scenario: A reported problem that went away at night gets an all-clear at 08:00
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And 2 hours have passed
    And the sensor reads co2=600
    And the reading has held for 5 minutes
    When 7 hours pass
    Then the chat receives 1 message
    And the message contains "✅ Воздух в норме"
    And the message contains "🕒 08:00"
