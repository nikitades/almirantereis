Feature: Notifications
  The bot posts a notification when any metric gets worse (🟢 → 🟡 → 🔴 → ⚫),
  and repeats it every 4 hours while anything is not green.
  A change counts only once it has held for 5 minutes, so short peaks and dips are ignored.
  Getting better is reported when everything is green again, or when a metric has
  dropped two levels since the last notification; smaller improvements are silent.
  Every notification shows all current readings (and the ventilation advice unless all is green),
  as the caption of the 24-hour chart (the same picture /now posts).

  Background:
    Given it is 10:00 in Lisbon
    And the sensor reads co2=600 pm25=5 pm10=10 humidity=50
    And the bot has polled the sensor

  @NOTIF-001
  Scenario: Yellow held for 5 minutes posts a notification with all readings
    Given the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message is:
      """
      🚨 Уведомление

      📈 CO₂: 🟢 → 🟡

      ━━━━━━━━━━━━━━

      🟡 CO₂ — 1100 ppm

      🟢 PM2.5 — 5 µg/m³

      🟢 PM10 — 10 µg/m³

      🟢 Влажность — 50 %

      ━━━━━━━━━━━━━━

      💨 Стоит сделать интенсивное проветривание 10 минут

      🕒 10:05
      """

  @NOTIF-002
  Scenario: Several metrics worsening at once post a single notification
    Given the sensor reads co2=1700 pm25=40
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟢 → 🔴"
    And the message contains "📈 PM2.5: 🟢 → 🔴"

  @NOTIF-003
  Scenario: Worsening from yellow to red posts again
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And the sensor reads co2=1700
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟡 → 🔴"
    And the message contains "🔴 CO₂ — 1700 ppm"

  @NOTIF-004
  Scenario: Jumping straight to black
    Given the sensor reads co2=2500
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟢 → ⚫"

  @NOTIF-005
  Scenario: Too dry also counts as worse
    Given the sensor reads humidity=25
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 Влажность: 🟢 → 🔴"

  @NOTIF-006
  Scenario: Staying at the same level is quiet
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    When 3 hours pass
    Then the chat receives no messages

  @NOTIF-007
  Scenario: Getting better by one level is quiet
    Given the sensor reads co2=1700
    And the reading has held for 5 minutes
    And the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives no messages

  @NOTIF-008
  Scenario: Hovering at a threshold does not re-trigger
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And the sensor reads co2=990
    And the reading has held for 5 minutes
    And the sensor reads co2=1050
    When the reading holds for 5 minutes
    Then the chat receives no messages

  @NOTIF-009
  Scenario: Clearly recovering re-arms the notification
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And the sensor reads co2=900
    And the reading has held for 5 minutes
    And the sensor reads co2=1050
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟢 → 🟡"

  @NOTIF-010
  Scenario: Reminder after 4 hours not green
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    When 239 minutes pass
    Then the chat receives no messages
    When 1 minute passes
    Then the chat receives 1 message
    And the message contains "⏰ Не в норме уже 4 ч"
    And the message contains "🟡 CO₂ — 1100 ppm"
    And the message contains "🟢 PM2.5 — 5 µg/m³"
    And the message contains "💨 Стоит сделать интенсивное проветривание 10 минут"
    And the message contains "🕒 14:05"

  @NOTIF-011
  Scenario: Reminders repeat every 4 hours
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    When 8 hours pass
    Then the chat receives 2 messages

  @NOTIF-012
  Scenario: A new worsening restarts the reminder countdown
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And 3 hours have passed
    And the sensor reads co2=1700
    And the reading has held for 5 minutes
    When 3 hours pass
    Then the chat receives no messages

  @NOTIF-013
  Scenario: All green never reminds
    When 8 hours pass
    Then the chat receives no messages

  @NOTIF-014
  Scenario: A notification comes with the 24-hour chart
    Given the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives a picture
    And the caption contains "🚨 Уведомление"
    And the caption contains "💨 Стоит сделать интенсивное проветривание 10 минут"

  @NOTIF-015
  Scenario: A peak shorter than 5 minutes is not reported
    Given the sensor reads co2=2500
    And the reading has held for 4 minutes
    And the sensor reads co2=600
    When 10 minutes pass
    Then the chat receives no messages

  @NOTIF-016
  Scenario: Only the level that held is reported
    Given the sensor reads co2=1700
    And the reading has held for 2 minutes
    And the sensor reads co2=1100
    When the reading holds for 3 minutes
    Then the chat receives 1 message
    And the message contains "📈 CO₂: 🟢 → 🟡"

  @NOTIF-017
  Scenario: Back to green posts an all-clear without advice
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And the sensor reads co2=600
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message is:
      """
      ✅ Воздух в норме

      📉 CO₂: 🟡 → 🟢

      ━━━━━━━━━━━━━━

      🟢 CO₂ — 600 ppm

      🟢 PM2.5 — 5 µg/m³

      🟢 PM10 — 10 µg/m³

      🟢 Влажность — 50 %

      ━━━━━━━━━━━━━━

      🕒 10:10
      """

  @NOTIF-018
  Scenario: A short dip into green is not an all-clear
    Given the sensor reads co2=1100
    And the reading has held for 5 minutes
    And the sensor reads co2=600
    And the reading has held for 3 minutes
    And the sensor reads co2=1100
    When 10 minutes pass
    Then the chat receives no messages

  @NOTIF-019
  Scenario: Getting better by two levels is reported
    Given the sensor reads co2=2500
    And the reading has held for 5 minutes
    And the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "🚨 Уведомление"
    And the message contains "📉 CO₂: ⚫ → 🟡"

  @NOTIF-020
  Scenario: Two one-level improvements in a row add up
    Given the sensor reads co2=2500
    And the reading has held for 5 minutes
    And the sensor reads co2=1700
    And the reading has held for 5 minutes
    And the sensor reads co2=1100
    When the reading holds for 5 minutes
    Then the chat receives 1 message
    And the message contains "📉 CO₂: ⚫ → 🟡"
