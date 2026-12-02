#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../include/hello.h"

void hello(void)
{
	printf("hello from c 2x\n");
	return;
}

void hello_name(const char *name)
{
	printf("hello %s from C\n", name);
	return;
}

int give_back(int num)
{
	printf("C> got %d\n", num);
	return num + 1;
}

void modify_num(int *num)
{
	printf("C> modifying %d\n", *num);
	*num = *num + 1;
}

char* modify_name(char *name)
{
	printf("C> modifying %s\n", name);
	int i = 0;
	while (*name != '\0')
	{
		*name = *name - 2;
		name++;
		i++;
	}
	name = name - i;
	printf("C> %s is modified\n", name);
	return name;
}
void shorten_str(char *str)
{
	printf("C> modifying %s\n", str);
	*str = '\0';
	printf("C> %s is modified\n", str);
}
void free_str(char *str)
{
	printf("C> dropping %s \n", str);
	free(str);
}

void display_str(const char *str)
{
	printf("%s\n", str);
}
char* give_str(const char *gift)
{
	char *give = calloc(strlen(gift) + 1, sizeof(give));
	if (give != NULL)
	{
		strcpy(give, gift);
	}
	return give;
}
void borrow_slice(const int* s, int len)
{
	printf("C borrowed sliced\n");
	int i = 0;
	for (i = 0; i < len; i++)
	{
		printf("%d ", s[i]);
	}
	printf("\n");
}
int* make_slice(size_t len)
{
	int* s = calloc(len, sizeof(s));	
	//int* s = malloc(len);	
	if (s != NULL)
	{
		int i = 0;
		int i_len = (int)len;
		for (i = 0; i < i_len; i++)
		{
			s[i] = i*2;
		}
	}
	return s;
}
void free_slice(int* s)
{
	free(s);
}