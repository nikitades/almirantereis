Feature: Traffic-light levels
  Every metric is shown as 🟢 green, 🟡 yellow, 🔴 red or ⚫ black (default thresholds).

  Background:
    Given it is 10:00 in Lisbon

  @LEVEL-001
  Scenario Outline: <metric>=<value> is shown as <light>
    Given the sensor reads <metric>=<value>
    When the chat sends "/now"
    Then the message contains "<light> <label> —"

    Examples: CO₂, ppm
      | metric | value | light | label |
      | co2    | 999   | 🟢    | CO₂   |
      | co2    | 1000  | 🟡    | CO₂   |
      | co2    | 1599  | 🟡    | CO₂   |
      | co2    | 1600  | 🔴    | CO₂   |
      | co2    | 1999  | 🔴    | CO₂   |
      | co2    | 2000  | ⚫    | CO₂   |

    Examples: PM2.5, µg/m³
      | metric | value | light | label |
      | pm25   | 14.9  | 🟢    | PM2.5 |
      | pm25   | 15    | 🟡    | PM2.5 |
      | pm25   | 35    | 🔴    | PM2.5 |
      | pm25   | 55    | ⚫    | PM2.5 |

    Examples: PM10, µg/m³
      | metric | value | light | label |
      | pm10   | 44    | 🟢    | PM10  |
      | pm10   | 45    | 🟡    | PM10  |
      | pm10   | 100   | 🔴    | PM10  |
      | pm10   | 150   | ⚫    | PM10  |

    Examples: Humidity, % (both too dry and too humid count)
      | metric   | value | light | label     |
      | humidity | 19.9  | ⚫    | Влажность |
      | humidity | 20    | 🔴    | Влажность |
      | humidity | 29.9  | 🔴    | Влажность |
      | humidity | 30    | 🟡    | Влажность |
      | humidity | 39.9  | 🟡    | Влажность |
      | humidity | 40    | 🟢    | Влажность |
      | humidity | 64.9  | 🟢    | Влажность |
      | humidity | 65    | 🟡    | Влажность |
      | humidity | 74.9  | 🟡    | Влажность |
      | humidity | 75    | 🔴    | Влажность |
      | humidity | 79.9  | 🔴    | Влажность |
      | humidity | 80    | ⚫    | Влажность |
