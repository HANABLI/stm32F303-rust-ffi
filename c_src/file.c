#include <stdlib.h>
#include <stdio.h>


void handle_data(void *ptr) {
    if (ptr != NULL) {
        int *int_ptr = (int *)ptr;
        printf("Handling data: %d\n", *int_ptr);
    } else {
        printf("Received NULL pointer.\n");
    }
}

void *create_buffer() {
    int *buffer = (int *)malloc(sizeof(int));
    if (buffer != NULL) {
        *buffer = 42;
        printf("Buffer created at %p with vlue %d\n", buffer, *buffer);
    }
    return (void *)buffer; // Return as void
}

void free_memory(void *ptr) {
    if (ptr != NULL) {
        printf("C: Freeing memory at %p\n", ptr);
        free(ptr);
    }
}

const char* get_ascii_string() {
    return "Hello World from C!";
}

void print_message(const char *msg) {
    if (msg != NULL) {
        printf("C received message: %s\n", msg);
    } else {
        printf("Received NULL pointer\n");
    }
}

typedef struct {
    const char* name;
    float price;
    unsigned int quantity;
} Item;

void print_item(const Item* item) {
    printf("Item: %s\n", item->name);
    printf("Price: €%.2f\n", item->price);
    printf("Quantity: %u\n", item->quantity);
    printf("Total: €%.2f\n", item->price * item->quantity);
}