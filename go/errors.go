package fluidtwophase

import "errors"

// ErrInvalidInput identifies invalid arguments.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies quantities with no finite value.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes a quantity with no finite value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
