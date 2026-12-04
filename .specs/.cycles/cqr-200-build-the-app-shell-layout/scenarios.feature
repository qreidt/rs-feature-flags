Feature: The admin shell and the dashboard
  Every signed-in page sits in the same frame: a sidebar with the app's sections, and a
  menu with the signed-in admin and Sign out. The dashboard is the admin's home page.
  Sections whose feature hasn't shipped yet lead to an error page until it does.

  Scenario Outline: Guests are sent to sign in
    Given I am not signed in
    When I open "<page>"
    Then I see the sign-in page

    Examples:
      | page       |
      | /          |
      | /dashboard |

  Scenario: Signing in lands on the dashboard
    Given an admin account for "admin@example.com" with the password "correct-horse"
    When I sign in as "admin@example.com" with the password "correct-horse"
    Then I see the dashboard
    And the sidebar marks Dashboard as the current section

  Scenario: Signing in returns me to the page I asked for
    Given I am not signed in
    And I opened "/dashboard" and was sent to sign in
    When I sign in
    Then I see the dashboard

  Scenario: Home is the dashboard for a signed-in admin
    Given I am signed in
    When I open "/"
    Then I see the dashboard

  Scenario: The sidebar lists every section of the admin
    Given I am signed in
    When I open the dashboard
    Then the sidebar lists Dashboard, Flags, Environments, SDK connections and API keys
    And it shows my name and email address

  Scenario: The dashboard says there are no flags yet
    Given I am signed in
    When I open the dashboard
    Then I see that there are no flags yet
    And I can go to Flags from there

  Scenario: A section that hasn't shipped shows an error
    Given I am signed in
    When I open Flags from the sidebar
    Then I see an error page

  Scenario: An admin signs out from the menu
    Given I am signed in
    When I open my menu and choose Sign out
    Then I see the sign-in page
    And I am not signed in

  Scenario: The back button can't show admin pages after signing out
    Given I signed in and opened the dashboard
    And I signed out
    When I press the browser's back button
    Then I don't see the dashboard

  Scenario: On a phone, the sidebar opens from a menu button
    Given I am signed in on a phone-sized screen
    When I open the dashboard
    Then the sidebar is hidden
    And a menu button opens it
