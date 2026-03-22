# Atividade Rust — Algoritmos
 
## Exercício 1 — Verificar Primeiro
**Complexidade:** O(1)
 
**Lógica do algoritmo:**  
A função verifica se a lista está vazia. Caso não esteja, retorna o primeiro elemento.
 
**Justificativa da complexidade:**  
O acesso ao primeiro elemento é direto, independente do tamanho da lista. Mesmo que a lista tenha muitos elementos, apenas o índice 0 é acessado.
 
---
 
## Exercício 2 — Somar Lista
**Complexidade:** O(n)
 
**Lógica do algoritmo:**  
Percorre todos os elementos da lista somando um por um até obter o total.
 
**Justificativa da complexidade:**  
O algoritmo precisa passar por todos os elementos da lista. Assim, quanto maior a lista, maior o tempo de execução, crescendo proporcionalmente a n.
 
---
 
## Exercício 3 — Busca Binária
**Complexidade:** O(log n)
 
**Lógica do algoritmo:**  
O algoritmo compara o elemento do meio com o valor procurado e descarta metade da lista a cada passo.
 
**Justificativa da complexidade:**  
A cada iteração, o tamanho da busca é reduzido pela metade. Isso faz com que o número de passos cresça de forma logarítmica em relação a n.
 
---
 
## Exercício 4 — Pares com Soma
**Complexidade:** O(n²)
 
**Lógica do algoritmo:**  
O algoritmo verifica todos os pares possíveis da lista e imprime aqueles cuja soma é igual ao valor alvo.
 
**Justificativa da complexidade:**  
Existem dois loops aninhados, onde cada elemento é comparado com os demais. Isso gera aproximadamente n × n operações.
 
---
 
## Exercício 5 — Imprimir Pares e Pares
**Complexidade:** O(n²)
 
**Lógica do algoritmo:**  
Primeiro percorre a lista imprimindo cada elemento. Depois, utiliza dois loops para imprimir todas as combinações possíveis de pares.
 
**Justificativa da complexidade:**  
O primeiro bloco é O(n), mas o segundo é O(n²). Como o termo dominante é o quadrático, a complexidade final fica O(n²).
 
---
 
## Exercício 6 — Potências de Dois
**Complexidade:** O(log n)
 
**Lógica do algoritmo:**  
Começa com o valor 1 e vai multiplicando por 2 até atingir o valor de n.
 
**Justificativa da complexidade:**  
Como o valor dobra a cada passo, o número de iterações cresce lentamente. Isso caracteriza um comportamento logarítmico.
 
---
 
## Exercício 7 — Fibonacci Recursivo
**Complexidade:** O(2^n)
 
**Lógica do algoritmo:**  
A função chama a si mesma duas vezes para calcular os dois valores anteriores da sequência.
 
**Justificativa da complexidade:**  
Cada chamada gera duas novas chamadas, fazendo com que o número total de execuções cresça rapidamente de forma exponencial.
 
---
 
## Exercício 8 — Ordenação Bolha
**Complexidade:** O(n²)
 
**Lógica do algoritmo:**  
Compara elementos vizinhos e os troca de posição caso estejam fora de ordem, repetindo esse processo várias vezes.
 
**Justificativa da complexidade:**  
São utilizados dois loops aninhados para garantir que todos os elementos sejam comparados, resultando em crescimento quadrático.
 
---
 
## Exercício 9 — Produto de Matrizes
**Complexidade:** O(n³)
 
**Lógica do algoritmo:**  
Para calcular cada posição da matriz resultante, o algoritmo percorre uma linha e uma coluna realizando multiplicações.
 
**Justificativa da complexidade:**  
São utilizados três loops aninhados, o que faz com que o número de operações cresça com o cubo de n.
 
---
 
## Exercício 10 — Merge Sort
**Complexidade:** O(n log n)
 
**Lógica do algoritmo:**  
Divide a lista em partes menores até restar apenas elementos únicos e depois realiza a junção ordenada dessas partes.
 
**Justificativa da complexidade:**  
A divisão da lista ocorre em log n níveis, e em cada nível é necessário percorrer todos os elementos para juntar as partes, resultando em n log n.
