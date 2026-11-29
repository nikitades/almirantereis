Feature: Commands
  The bot only talks in its configured chat (a group or channel); every other chat is ignored.

  Background:
    Given it is 10:00 in Lisbon
    And the sensor reads co2=600 pm25=5 pm10=10 humidity=50

  @CMD-001
  Scenario: /now posts the current measurements
    When the chat sends "/now"
    Then the chat receives 1 message
    And the message is:
      """
      📊 Измерения

      🟢 CO₂ — 600 ppm

      🟢 PM2.5 — 5 µg/m³

      🟢 PM10 — 10 µg/m³

      🟢 Влажность — 50 %

      🕒 10:00
      """

  @CMD-002
  Scenario: /now gives no advice, even when the air is bad
    Given the sensor reads co2=1700
    When the chat sends "/now"
    Then the message contains "🔴 CO₂ — 1700 ppm"
    And the message does not contain "проветривание"

  @CMD-003
  Scenario: /now addressed to this bot works
    When the chat sends "/now@co2_aware_bot"
    Then the chat receives 1 message

  @CMD-004
  Scenario: /now addressed to another bot is ignored
    When the chat sends "/now@other_bot"
    Then the chat receives no messages

  @CMD-005
  Scenario: Other chats are ignored
    When chat 555 sends "/now"
    Then the chat receives no messages

  @CMD-006
  Scenario Outline: Unknown commands and plain text are ignored
    When the chat sends "<text>"
    Then the chat receives no messages

    Examples:
      | text   |
      | /start |
      | привет |
      | now    |
