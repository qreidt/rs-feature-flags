Feature: Sign in and sign out
  Admins sign in to the web admin with their email address and password, and sign out
  when they are done. There is no public sign-up: in v1, accounts come from the database
  seeder. Until CQR-202 adds the dashboard, the home page is "/".

  Scenario: An admin signs in
    Given an admin account for "admin@example.com" with the password "correct-horse"
    When I sign in as "admin@example.com" with the password "correct-horse"
    Then I am signed in
    And I land on the home page

  Scenario: The email address is not case-sensitive
    Given an admin account for "admin@example.com" with the password "correct-horse"
    When I sign in as "Admin@Example.com" with the password "correct-horse"
    Then I am signed in

  Scenario Outline: Wrong credentials keep me out
    Given an admin account for "admin@example.com" with the password "correct-horse"
    When I sign in as "<email>" with the password "<password>"
    Then I stay on the sign-in page
    And I see "These credentials do not match our records." under the email field
    And I am not signed in

    Examples:
      | email              | password       |
      | admin@example.com  | wrong-password |
      | nobody@example.com | correct-horse  |

  Scenario: Repeated failures lock the sign-in form for a while
    Given an admin account for "admin@example.com" with the password "correct-horse"
    And I failed to sign in as "admin@example.com" 5 times in the last minute
    When I sign in as "admin@example.com" with the password "correct-horse"
    Then I stay on the sign-in page
    And I am told how many seconds to wait before trying again
    And I am not signed in

  Scenario: Remember me keeps me signed in after my session ends
    Given I signed in with "Remember me" checked
    When my session ends
    And I come back to the admin
    Then I am still signed in

  Scenario: A signed-in admin skips the sign-in page
    Given I am signed in
    When I open the sign-in page
    Then I land on the home page

  Scenario: An admin signs out
    Given I am signed in with "Remember me" checked
    When I sign out
    Then I see the sign-in page
    And I am not signed in

  Scenario: The seeded account works out of the box
    Given a fresh database filled by the seeder
    When I sign in as "test@example.com" with the password "password"
    Then I am signed in
