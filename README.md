# OpenClueless

Assistente para reuniões de trabalho: ouve a chamada, sugere o que dizer com base nos teus
documentos, e a janela fica de fora da partilha de ecrã.

Fork do [OpenCluely](https://github.com/TechyCSR/OpenCluely) (MIT, © TechyCSR), com uma base
de conhecimento e um perfil de reunião.

## Instalar (Windows 10/11 x64)

**Versão de teste.** Usa o teu PC pessoal, sem documentos de trabalho nem de clientes.

1. Descarrega o instalador em [Releases](../../releases).
2. Corre o `.exe`. O instalador não está assinado, por isso o Windows mostra um aviso:
   **Mais informações → Executar mesmo assim**.

**Compilar na tua máquina**

Precisas de Node 22+, Rust (`stable-x86_64-pc-windows-msvc`), Visual Studio 2022 Build Tools
(*Desktop development with C++*, CMake, Ninja) e LLVM (`LIBCLANG_PATH` definido).

```powershell
npm ci
npx tauri build --bundles nsis
# instalador em src-tauri\target\release\bundle\nsis\
```

## Primeira utilização

1. No assistente inicial, o **Claude** já vem escolhido. Cria uma chave em
   [platform.claude.com](https://platform.claude.com), cola-a e carrega em **Testar**. A API é paga à
   parte da subscrição do Claude. Podes escolher outro fornecedor.
   Para transcrição em português usa o modelo Whisper **Small** ou **Large v3 Turbo**
   (o *Base English* só percebe inglês).
2. `Ctrl+,` → **Documentos**: adiciona PDF, DOCX, DOC, OneNote (`.one`), TXT ou MD. Usa **Testar a pesquisa**
   para confirmar que a pergunta encontra o excerto certo.
3. **Áudio**: confirma o idioma (por defeito, Português).
4. Na barra, o perfil é **Reunião de trabalho**. `Alt+R` começa e para a escuta.

## Antes de usar numa reunião a sério

- **Testa a invisibilidade** com uma segunda conta ou dispositivo. Depende da versão do
  Windows e da aplicação de chamada.
- **Carrega os documentos antes da chamada.** A janela do Windows para escolher ficheiros
  pode aparecer na partilha.
- **Consentimento.** Transcrever a voz de outras pessoas pode exigir o acordo delas
  (RGPD e regras da empresa).
- **Dados de clientes.** Os documentos ficam no disco, mas os excertos usados em cada resposta
  vão para o fornecedor de IA escolhido. Para nada sair da máquina, instala o
  [Ollama](https://ollama.com), corre `ollama pull gemma3:4b` e carrega em **Ativar modo 100% local**.

## Base de conhecimento

- **Pastas do PC:** em **Documentos → Ligar pasta**, a app lê os PDF, DOCX, DOC, OneNote, TXT, MD e CSV da pasta e
  das subpastas (até 500), e volta a verificar quando abre. Só lê, nunca altera os ficheiros. Ignora código,
  registos, ficheiros ocultos e os que estão só na nuvem (OneDrive).
- **OneNote:** usa ficheiros de secção `.one`, em **Escolher ficheiros** ou numa pasta ligada. No OneNote para
  Windows, **Ficheiro → Exportar → Secção** cria o `.one`. Lê títulos, texto, listas, tabelas e o texto que o
  OneNote reconheceu nas imagens. O ficheiro é uma cópia: para ver notas novas, exporta outra vez.
  Secções com palavra-passe e escrita à mão não são lidas.
- Pesquisa por palavras (BM25), sem configuração. Com Ollama (`ollama pull nomic-embed-text`)
  junta pesquisa por significado; carrega uma vez em **Processar documentos**, e os seguintes entram sozinhos.
- Limites por documento: 20 MB (secções do OneNote em pastas ligadas: 200 MB), 2 000 000 caracteres, 1 000 páginas. Acima disso, a lista avisa
  que o fim não foi indexado.
- PDF digitalizados (só imagem) não têm texto para indexar.
- **Histórico:** em **Definições → Privacidade** podes não guardar as conversas. Ao desligar, o ficheiro é apagado.
- **Cifra:** os documentos indexados, as conversas e o perfil ficam cifrados no disco (AES-256-GCM). A chave
  está no Gestor de Credenciais do Windows, na tua conta. Protege cópias dos ficheiros, não protege de um
  programa a correr com a tua conta. Se a chave se perder, volta a adicionar os documentos: os originais não mudam.
  O registo técnico (`logs`) e as definições não são cifrados.

## Problemas

Encontraste algum? Abre um [issue](../../issues), sem chaves da API nem documentos.

## Atualizações

A atualização automática está desligada: a do projeto original substituiria esta aplicação
pelo OpenCluely.

## Licença

MIT. Ver [LICENSE](LICENSE); mantém o aviso de copyright do autor original.
