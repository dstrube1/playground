package main

/*
//to run:
go run hello_0.go

Go in 100 seconds:
https://www.youtube.com/watch?v=446E-r0rXHI

4:06 here:
https://www.youtube.com/watch?v=0y6RKiIk6cs
race condition

Concurrency with Go routines
*/

//1 import:
import "fmt"

func main() {
	var count = 0
	
	//The following gives an error:
	//go func() {count += 1}()
	//go func() {count += 1}() // <- potential race condition
	// command-line-arguments: open /var/folders/[...]/exe/hello_0: operation not permitted
	// Plus warning from antivirus scanner
	fmt.Println("Count = %v", count)
	fmt.Println("Done.")
}


/*


*/
