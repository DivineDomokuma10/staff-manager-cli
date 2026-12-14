# Rust Practice Challenge: Employee Management System

**Difficulty:** Beginner\
**Scope:** Rust Book, Chapters 1--7.2

## Project Overview

Build a command-line application called **StaffManager** that manages
employee records for a small company.

The company needs a simple system that allows an administrator to
register employees, view employee information, update employee details,
and manage their employment status.

The application should run entirely in the terminal.

## Problem Statement

Currently, the company maintains employee information manually. This
makes it difficult to retrieve employee records, update information, and
keep track of active and inactive employees.

Your task is to build a program that solves this problem.

## Functional Requirements

### 1. Employee Registration

The application must allow an administrator to register a new employee.

Each employee must have:

-   Employee ID
-   Full name
-   Age
-   Department
-   Job title
-   Employment status

### 2. Department Management

Employees must belong to one of the following departments:

-   Engineering
-   Finance
-   Human Resources
-   Marketing
-   Operations

An employee cannot belong to a department outside this list.

### 3. Employment Status

Every employee must have one of the following employment statuses:

-   Active
-   OnLeave
-   Terminated

### 4. View Employee Records

The administrator must be able to:

-   View all registered employees.
-   View an individual employee's information.
-   View employees belonging to a particular department.
-   View employees based on their employment status.

### 5. Update Employee Information

The administrator must be able to update an employee's:

-   Full name
-   Age
-   Department
-   Job title
-   Employment status

The employee ID must remain unchanged.

### 6. Employee Removal

The administrator must be able to remove an employee from the system
using their employee ID.

### 7. Application Menu

The application must present a menu that allows the administrator to
navigate between all available operations.

The application should continue running until the administrator
explicitly chooses to exit.

## Technical Requirements

Your implementation must satisfy the following:

1.  Use Rust structs and enums appropriately.
2.  Use functions to separate responsibilities.
3.  Apply ownership and borrowing appropriately.
4.  Use mutable and immutable variables where appropriate.
5.  Use control flow to manage application operations.
6.  Use pattern matching where appropriate.
7.  Organize the application using Rust modules.
8.  Apply Rust's module privacy rules appropriately.
9.  Do not use external crates.
10. Do not use a database or file storage.

## Project Structure

Organize your project into multiple modules. You are responsible for
deciding how to structure them.

## Completion Criteria

The project is considered complete when an administrator can
successfully:

-   Register multiple employees.
-   View employee records.
-   Filter employees by department and employment status.
-   Update existing employee information.
-   Remove employees.
-   Navigate the application without restarting it after every
    operation.

## Restrictions

Do not use concepts you haven't studied yet. Do not use vectors,
collections, error handling, or other unstudied Rust features.

Build the application using only what you've learned up to Chapter 7.2.
