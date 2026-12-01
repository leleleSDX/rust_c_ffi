#ifndef HELLO_H
#define HELLO_H

void hello(void);
void hello_name(const char *name);
int give_back(int num);
void modify_num(int *num);
char* modify_name(char *name);
void shorten_str(char *str);
void free_str(char *str);
char* give_str(const char *gift);
void borrow_slice(const int*, int);
int* make_slice(size_t);
void free_slice(int*);
#endif
