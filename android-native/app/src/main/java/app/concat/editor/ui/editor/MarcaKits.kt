// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah
// MyVideomaker (versão Duet): kits de marca no celular, montados sobre o que
// o Concat já faz - sobreposição (importOverlay), título (addTextClip),
// fonte do projeto (addFont) e posição na tela (setClipTransform).

package app.concat.editor.ui.editor

import android.content.Context
import android.graphics.BitmapFactory
import android.net.Uri
import android.provider.OpenableColumns
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.concat.editor.R
import app.concat.editor.ui.components.AccentButton
import app.concat.editor.ui.components.ChoiceChip
import app.concat.editor.ui.components.GhostButton
import app.concat.editor.ui.components.PanelLabel
import app.concat.editor.ui.components.ToolPanel
import app.concat.editor.ui.theme.ConcatColors
import app.concat.editor.ui.theme.ConcatType
import app.concat.editor.ui.theme.Spacing
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.util.zip.ZipInputStream

/**
 * Onde um elemento da marca fica na tela: deslocamento a partir do centro,
 * em fração do quadro (positivo para a direita e para baixo), como o
 * `setClipTransform` do Concat espera. [NAO] é "não usar".
 */
enum class Posicao(val chave: String, val x: Double, val y: Double, val rotulo: Int) {
    NAO("nao", 0.0, 0.0, R.string.duet_posNone),
    TOPO_ESQ("topoEsquerda", -0.33, -0.40, R.string.duet_posTopLeft),
    TOPO("topo", 0.0, -0.40, R.string.duet_posTop),
    TOPO_DIR("topoDireita", 0.33, -0.40, R.string.duet_posTopRight),
    CENTRO("centro", 0.0, 0.0, R.string.duet_posCenter),
    BAIXO_ESQ("baixoEsquerda", -0.33, 0.40, R.string.duet_posBottomLeft),
    BAIXO("baixo", 0.0, 0.40, R.string.duet_posBottom),
    BAIXO_DIR("baixoDireita", 0.33, 0.40, R.string.duet_posBottomRight);

    companion object {
        fun de(chave: String?, padrao: Posicao) = entries.firstOrNull { it.chave == chave } ?: padrao
    }
}

/** Os quatro elementos que a marca põe no vídeo, cada um no seu lugar. */
enum class Elemento(val chave: String, val rotulo: Int, val padrao: Posicao) {
    LOGO("logo", R.string.duet_logo, Posicao.TOPO_DIR),
    SIMBOLO("simbolo", R.string.duet_symbol, Posicao.NAO),
    NOME("nome", R.string.duet_brandName, Posicao.NAO),
    SLOGAN("slogan", R.string.duet_slogan, Posicao.BAIXO),
}

/** Uma fonte da marca: o arquivo e o nome de família que os títulos usam. */
data class FonteMarca(val familia: String, val arquivo: File)

/** Um kit de marca guardado no celular, na pasta [pasta]. */
data class KitMarca(
    val id: String,
    val pasta: File,
    val nome: String,
    val slogan: String,
    val cores: List<String>,
    val corTexto: String,
    val fontes: List<FonteMarca>,
    val logo: File?,
    val simbolos: List<File>,
    val posicoes: Map<Elemento, Posicao>,
) {
    val familia: String? get() = fontes.firstOrNull()?.familia

    fun json(): JSONObject = JSONObject()
        .put("nome", nome)
        .put("slogan", slogan)
        .put("cores", JSONArray(cores))
        .put("corTexto", corTexto)
        .put("fontes", JSONArray().apply { fontes.forEach { put(JSONObject().put("familia", it.familia).put("arquivo", it.arquivo.name)) } })
        .put("logo", logo?.name ?: JSONObject.NULL)
        .put("simbolos", JSONArray(simbolos.map { it.name }))
        .put("posicoes", JSONObject().apply { posicoes.forEach { (e, p) -> put(e.chave, p.chave) } })
}

/**
 * Os kits de marca: cada um numa pasta em `files/kits`, com os arquivos da
 * marca e um `kit.json`. Um kit chega por "Importar kit": um .zip (com ou
 * sem kit.json dentro) ou arquivos soltos - PNG/SVG/JPG/WEBP viram logo e
 * símbolos (o que tiver "logo" no nome é o logo), TTF/OTF viram as fontes,
 * e cores/slogan vêm do kit.json ou de `cores.txt` / `slogan.txt`.
 */
class KitStore(private val context: Context) {
    private val raiz: File get() = File(context.filesDir, "kits").apply { mkdirs() }

    fun todos(): List<KitMarca> =
        raiz.listFiles()?.filter { it.isDirectory }?.sortedBy { it.lastModified() }?.mapNotNull { ler(it) } ?: emptyList()

    fun salvar(kit: KitMarca) = File(kit.pasta, "kit.json").writeText(kit.json().toString(2))

    fun apagar(kit: KitMarca) {
        // Nada se perde de vez: o kit vai para a lixeira dos kits.
        val lixeira = File(context.filesDir, "kits-lixeira").apply { mkdirs() }
        kit.pasta.renameTo(File(lixeira, "${kit.pasta.name}-${System.currentTimeMillis()}"))
    }

    private fun ler(pasta: File): KitMarca? {
        val arquivo = File(pasta, "kit.json")
        if (!arquivo.isFile) return null
        val j = runCatching { JSONObject(arquivo.readText()) }.getOrNull() ?: return null
        fun f(nome: String?) = nome?.takeIf { it.isNotEmpty() }?.let { File(pasta, it) }?.takeIf { it.isFile }
        val cores = j.optJSONArray("cores").strings()
        val fontes = j.optJSONArray("fontes")?.let { a ->
            (0 until a.length()).mapNotNull { i ->
                val o = a.optJSONObject(i) ?: return@mapNotNull null
                f(o.optString("arquivo"))?.let { FonteMarca(o.optString("familia").ifEmpty { familiaDe(it) ?: it.nameWithoutExtension }, it) }
            }
        } ?: emptyList()
        val pos = j.optJSONObject("posicoes")
        return KitMarca(
            id = pasta.name,
            pasta = pasta,
            nome = j.optString("nome").ifEmpty { pasta.name },
            slogan = j.optString("slogan"),
            cores = cores,
            corTexto = j.optString("corTexto").ifEmpty { cores.firstOrNull() ?: "#ffffff" },
            fontes = fontes,
            logo = f(j.optString("logo").takeIf { !j.isNull("logo") }),
            simbolos = j.optJSONArray("simbolos").strings().mapNotNull { f(it) },
            posicoes = Elemento.entries.associateWith { Posicao.de(pos?.optString(it.chave), it.padrao) },
        )
    }

    /** Um kit novo a partir do que foi escolhido no celular. */
    fun importar(uris: List<Uri>): KitMarca {
        val resolver = context.contentResolver
        val pasta = File(raiz, "kit-${System.currentTimeMillis()}").apply { mkdirs() }
        var nomeSugerido: String? = null
        for (uri in uris) {
            val nome = nomeDe(uri)
            val entrada = resolver.openInputStream(uri) ?: throw IOException("Não deu para abrir $nome")
            if (nome.endsWith(".zip", ignoreCase = true)) {
                nomeSugerido = nomeSugerido ?: nome.substringBeforeLast('.')
                ZipInputStream(entrada.buffered()).use { zip -> extrair(zip, pasta) }
            } else {
                entrada.use { e -> File(pasta, seguro(nome)).outputStream().use { e.copyTo(it) } }
            }
        }
        val arquivos = pasta.listFiles()?.filter { it.isFile } ?: emptyList()
        val dado = arquivos.firstOrNull { it.name.equals("kit.json", ignoreCase = true) }
            ?.let { runCatching { JSONObject(it.readText()) }.getOrNull() } ?: JSONObject()
        fun porNome(n: String?) = n?.takeIf { it.isNotEmpty() }?.let { alvo -> arquivos.firstOrNull { it.name.equals(File(alvo).name, ignoreCase = true) } }

        val imagens = arquivos.filter { it.extension.lowercase() in IMAGENS }.sortedBy { it.name.lowercase() }
        val logo = porNome(dado.optString("logo")) ?: imagens.firstOrNull { it.name.contains("logo", ignoreCase = true) } ?: imagens.firstOrNull()
        val simbolos = dado.optJSONArray("simbolos").strings().mapNotNull { porNome(it) }.ifEmpty { imagens.filter { it != logo } }
        val fontes = arquivos.filter { it.extension.lowercase() in FONTES }.sortedBy { it.name.lowercase() }
            .map { FonteMarca(familiaDe(it) ?: it.nameWithoutExtension, it) }
            .let { lista ->
                // A fonte que o kit.json nomeia vem primeiro: é a dos títulos.
                val pedida = dado.optString("fonte")
                lista.sortedBy { if (pedida.isNotEmpty() && it.familia.equals(pedida, ignoreCase = true)) 0 else 1 }
            }
        val txt = { n: String -> arquivos.firstOrNull { it.name.equals(n, ignoreCase = true) }?.readText()?.trim() }
        val cores = dado.optJSONArray("cores").strings().ifEmpty { HEX.findAll(txt("cores.txt") ?: txt("colors.txt") ?: "").map { it.value }.toList() }
            .map { normalizarCor(it) }.distinct()
        val pos = dado.optJSONObject("posicoes")
        val kit = KitMarca(
            id = pasta.name,
            pasta = pasta,
            nome = dado.optString("nome").ifEmpty { dado.optString("name") }.ifEmpty { nomeSugerido ?: context.getString(R.string.duet_newKit) },
            slogan = dado.optString("slogan").ifEmpty { txt("slogan.txt") ?: "" },
            cores = cores,
            corTexto = dado.optString("corTexto").ifEmpty { cores.firstOrNull() ?: "#ffffff" },
            fontes = fontes,
            logo = logo,
            simbolos = simbolos,
            posicoes = Elemento.entries.associateWith { Posicao.de(pos?.optString(it.chave), it.padrao) },
        )
        salvar(kit)
        return kit
    }

    private fun extrair(zip: ZipInputStream, pasta: File) {
        while (true) {
            val item = zip.nextEntry ?: break
            val nome = File(item.name).name
            // Só os arquivos da marca, sem pastas nem lixo do Mac.
            if (!item.isDirectory && nome.isNotEmpty() && !item.name.contains("__MACOSX") && !nome.startsWith(".")) {
                var alvo = File(pasta, seguro(nome))
                if (alvo.exists()) alvo = File(pasta, "${System.nanoTime()}-${seguro(nome)}")
                alvo.outputStream().use { zip.copyTo(it) }
            }
            zip.closeEntry()
        }
    }

    private fun nomeDe(uri: Uri): String {
        var nome = "arquivo-${System.currentTimeMillis()}"
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) nome = it.getString(0) ?: nome
        }
        return nome
    }

    companion object {
        val IMAGENS = setOf("png", "svg", "jpg", "jpeg", "webp")
        val FONTES = setOf("ttf", "otf")
        private val HEX = Regex("#[0-9a-fA-F]{6}\\b|#[0-9a-fA-F]{3}\\b")

        private fun seguro(nome: String) = nome.replace(Regex("[/\\\\:*?\"<>|]"), "_")

        private fun JSONArray?.strings(): List<String> =
            if (this == null) emptyList() else (0 until length()).mapNotNull { optString(it).takeIf { s -> s.isNotEmpty() } }

        fun normalizarCor(c: String): String {
            val h = c.trim().removePrefix("#")
            val seis = if (h.length == 3) h.map { "$it$it" }.joinToString("") else h
            return "#" + seis.lowercase()
        }

        /**
         * O nome de família que a fonte diz de si (tabela `name` do
         * TrueType/OpenType: o nome tipográfico, id 16, ou o de família,
         * id 1) - o mesmo que o motor procura quando um título pede a fonte.
         */
        fun familiaDe(arquivo: File): String? = runCatching {
            RandomAccessFile(arquivo, "r").use { f ->
                fun u16(at: Long): Int { f.seek(at); return f.readUnsignedShort() }
                fun u32(at: Long): Long { f.seek(at); return f.readInt().toLong() and 0xffffffffL }
                val tabelas = u16(4)
                var nameAt = -1L
                for (i in 0 until tabelas) {
                    val rec = 12L + i * 16
                    f.seek(rec)
                    val tag = ByteArray(4).also { f.readFully(it) }.toString(Charsets.US_ASCII)
                    if (tag == "name") { nameAt = u32(rec + 8); break }
                }
                if (nameAt < 0) return@use null
                val count = u16(nameAt + 2)
                val strings = nameAt + u16(nameAt + 4)
                var melhor: Pair<Int, String>? = null
                for (i in 0 until count) {
                    val rec = nameAt + 6 + i * 12L
                    val plataforma = u16(rec)
                    val idioma = u16(rec + 4)
                    val id = u16(rec + 6)
                    if (id != 1 && id != 16) continue
                    val tam = u16(rec + 8)
                    val off = u16(rec + 10)
                    f.seek(strings + off)
                    val bytes = ByteArray(tam).also { f.readFully(it) }
                    val texto = when (plataforma) {
                        3, 0 -> String(bytes, Charsets.UTF_16BE)
                        1 -> String(bytes, Charsets.ISO_8859_1)
                        else -> continue
                    }.trim()
                    if (texto.isEmpty()) continue
                    // O tipográfico em inglês do Windows ganha; depois qualquer um.
                    val nota = (if (id == 16) 4 else 0) + (if (plataforma == 3) 2 else 0) + (if (idioma == 0x409 || plataforma == 1) 1 else 0)
                    if (melhor == null || nota > melhor.first) melhor = nota to texto
                }
                melhor?.second
            }
        }.getOrNull()
    }
}

/** Uma imagem do kit em miniatura: PNG/JPG/WEBP desenhados, SVG pelo nome (o motor é quem desenha SVG). */
@Composable
private fun Miniatura(arquivo: File, selecionado: Boolean = false, onClick: () -> Unit) {
    val bitmap = remember(arquivo.path) {
        if (arquivo.extension.equals("svg", true)) null
        else runCatching {
            val o = BitmapFactory.Options().apply { inSampleSize = 4 }
            BitmapFactory.decodeFile(arquivo.path, o)?.asImageBitmap()
        }.getOrNull()
    }
    Box(
        Modifier.size(64.dp).clip(RoundedCornerShape(10.dp)).background(ConcatColors.raised)
            .border(if (selecionado) 2.dp else 0.dp, ConcatColors.accent, RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(bitmap, arquivo.name, Modifier.size(56.dp), contentScale = ContentScale.Fit)
        } else {
            Text(
                arquivo.nameWithoutExtension, style = ConcatType.caption, color = ConcatColors.fgDim,
                textAlign = TextAlign.Center, maxLines = 3, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(4.dp),
            )
        }
    }
}

private fun corDe(hex: String): Color = runCatching { Color(android.graphics.Color.parseColor(hex)) }.getOrDefault(Color.White)

/**
 * A aba Marca: escolher o kit, importar um novo, dizer onde vão logo,
 * símbolo, nome e slogan, e pôr tudo no vídeo com "Aplicar marca". Os
 * símbolos e figurinhas do kit ficam numa prateleira só dele: um toque põe
 * o símbolo no ponto em que o vídeo está.
 */
@Composable
fun MarcaPanel(
    kits: List<KitMarca>,
    onImportar: () -> Unit,
    onSalvar: (KitMarca) -> Unit,
    onApagar: (KitMarca) -> Unit,
    onAplicar: (KitMarca) -> Unit,
    onSimbolo: (KitMarca, File) -> Unit,
    onClose: () -> Unit,
) {
    var escolhido by remember { mutableStateOf<String?>(null) }
    val kit = kits.firstOrNull { it.id == escolhido } ?: kits.lastOrNull()
    ToolPanel(stringResource(R.string.duet_brandKits), onClose = onClose, onConfirm = onClose) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            GhostButton(stringResource(R.string.duet_importKit), onImportar)
            Spacer(Modifier.size(Spacing.xs))
            if (kit != null) AccentButton(stringResource(R.string.duet_applyBrand), { onAplicar(kit) })
        }
        if (kit == null) {
            PanelLabel(stringResource(R.string.duet_noKits))
            return@ToolPanel
        }
        if (kits.size > 1) {
            LazyRow(horizontalArrangement = Arrangement.spacedBy(Spacing.xs), modifier = Modifier.padding(top = Spacing.xs)) {
                items(kits, key = { it.id }) { k -> ChoiceChip(k.nome, k.id == kit.id, { escolhido = k.id }) }
            }
        }

        // Nome e slogan: o que vem no kit, e dá para mudar aqui.
        var nome by remember(kit.id) { mutableStateOf(kit.nome) }
        var slogan by remember(kit.id) { mutableStateOf(kit.slogan) }
        OutlinedTextField(
            nome, { nome = it }, label = { Text(stringResource(R.string.duet_brandName)) }, singleLine = true,
            modifier = Modifier.fillMaxWidth().padding(top = Spacing.xs),
        )
        OutlinedTextField(
            slogan, { slogan = it }, label = { Text(stringResource(R.string.duet_slogan)) }, singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )
        if (nome != kit.nome || slogan != kit.slogan) {
            GhostButton(stringResource(R.string.duet_save), { onSalvar(kit.copy(nome = nome.trim(), slogan = slogan.trim())) })
        }

        // A paleta: a cor tocada é a dos textos da marca.
        if (kit.cores.isNotEmpty()) {
            PanelLabel(stringResource(R.string.duet_colors))
            Row(horizontalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                kit.cores.forEach { c ->
                    Box(
                        Modifier.size(32.dp).clip(CircleShape).background(corDe(c))
                            .border(if (c == kit.corTexto) 3.dp else 1.dp, if (c == kit.corTexto) ConcatColors.accent else ConcatColors.lineStrong, CircleShape)
                            .clickable { onSalvar(kit.copy(corTexto = c)) },
                    )
                }
            }
        }
        if (kit.fontes.isNotEmpty()) {
            PanelLabel(stringResource(R.string.duet_fonts) + ": " + kit.fontes.joinToString(", ") { it.familia })
        }

        // Onde cada elemento fica.
        Elemento.entries.forEach { el ->
            val disponivel = when (el) {
                Elemento.LOGO -> kit.logo != null
                Elemento.SIMBOLO -> kit.simbolos.isNotEmpty()
                Elemento.NOME -> nome.isNotBlank()
                Elemento.SLOGAN -> slogan.isNotBlank()
            }
            if (!disponivel) return@forEach
            PanelLabel(stringResource(el.rotulo))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                items(Posicao.entries) { p ->
                    ChoiceChip(stringResource(p.rotulo), kit.posicoes[el] == p, {
                        onSalvar(kit.copy(nome = nome.trim(), slogan = slogan.trim(), posicoes = kit.posicoes + (el to p)))
                    })
                }
            }
        }

        // A prateleira de símbolos e figurinhas desta marca.
        val prateleira = listOfNotNull(kit.logo) + kit.simbolos
        if (prateleira.isNotEmpty()) {
            PanelLabel(stringResource(R.string.duet_symbols))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(Spacing.xs)) {
                items(prateleira, key = { it.path }) { arquivo -> Miniatura(arquivo) { onSimbolo(kit, arquivo) } }
            }
        }
        Spacer(Modifier.height(Spacing.xs))
        GhostButton(stringResource(R.string.duet_deleteKit), { onApagar(kit) })
        Spacer(Modifier.height(Spacing.xs))
    }
}
