# Demo Queries
## Demonstrating lexer
```
.tokens SELECT name,gpa FROM students WHERE gpa >= 3.5;
```

## Demonstrating parser and AST
```
.ast SELECT name,gpa FROM students WHERE gpa >= 3.5;
```

## Demonstrate successful execution
```
SELECT name,gpa FROM students WHERE gpa >= 3.5 
```

## Demonstrate error handling
```
SELECT name FROM students WHERE gpa ! 3.5;
```

## String literal recognition
```
SELECT course_name, credits FROM courses WHERE department = 'Computer Science'
```

## Demonstrate limitation (real SQL can do but not our mini-SQL)
```
SELECT course_name FROM courses WHERE enrollment = capacity;
```
- This is valid query in standard SQL for finding full courses, but our parser only supports comparing a column against a number or literal


