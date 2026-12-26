import XCTest

/// Utilise les applications déjà installées dans le simulateur, et prend des captures.
@MainActor
final class Essai: XCTestCase {
    private let systeme = XCUIApplication(bundleIdentifier: "com.apple.springboard")

    override func setUp() async throws { continueAfterFailure = false }

    private func lancer(_ nom: String) -> XCUIApplication {
        let app = XCUIApplication(bundleIdentifier: nom)
        app.launch()
        return app
    }

    private func capture(_ nom: String) {
        sleep(1)
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: "/tmp/captures-ios/\(nom).png"))
    }

    private func attendre(_ element: XCUIElement, _ secondes: Double = 15, _ ligne: UInt = #line) {
        if !element.waitForExistence(timeout: secondes) {
            capture("echec-\(ligne)")
            XCTFail("introuvable : \(element)", line: ligne)
        }
    }

    private func toucher(_ element: XCUIElement, _ ligne: UInt = #line) {
        attendre(element, 15, ligne)
        element.firstMatch.tap()
    }

    /// iOS propose parfois d'enregistrer le mot de passe.
    private func refuserMotDePasse() {
        let non = systeme.buttons["Not Now"]
        if non.waitForExistence(timeout: 3) { non.tap() }
    }

    /// Balaie le milieu de la page : 1 vers la suivante, -1 vers la précédente.
    private func balayer(_ app: XCUIApplication, _ vers: Int, _ hauteur: Double = 0.55) {
        let droite = app.coordinate(withNormalizedOffset: CGVector(dx: 0.88, dy: hauteur))
        let gauche = app.coordinate(withNormalizedOffset: CGVector(dx: 0.14, dy: hauteur))
        (vers > 0 ? droite : gauche).press(forDuration: 0.02, thenDragTo: vers > 0 ? gauche : droite, withVelocity: .fast, thenHoldForDuration: 0)
        sleep(1)
    }

    private func choisi(_ app: XCUIApplication, _ nom: String, _ ligne: UInt = #line) {
        if !app.buttons[nom].firstMatch.isSelected {
            capture("echec-\(ligne)")
            XCTFail("l'onglet \(nom) devrait être choisi", line: ligne)
        }
    }

    func test0Vitrine() {
        let app = lancer("framework.rust.vitrine")
        attendre(app.buttons["Fil"])
        sleep(3)
        capture("v01-fil")
        balayer(app, 1)
        choisi(app, "Vidéos")
        sleep(3)
        capture("v02-videos")
        app.swipeUp()
        sleep(2)
        capture("v03-videos-suivante")
        balayer(app, 1)
        choisi(app, "Galerie")
        capture("v04-galerie")
        balayer(app, 1)
        choisi(app, "Agenda")
        capture("v05-agenda")
        balayer(app, 1)
        choisi(app, "Agenda")
        for _ in 0..<3 { balayer(app, -1) }
        choisi(app, "Fil")
        // Les cercles gardent leur propre geste.
        balayer(app, 1, 0.21)
        choisi(app, "Fil")
        balayer(app, -1, 0.21)
        app.swipeUp()
        sleep(2)
        capture("v06-fil-video")
        app.swipeUp()
        sleep(1)
        capture("v07-fil-suite")
        toucher(app.buttons["Accueil"])
        sleep(1)
        capture("v08-remonte")
        toucher(app.buttons["Créer"])
        attendre(app.buttons["Répondre"])
        capture("v09-panneau")
        toucher(app.buttons["Signaler"])
        attendre(app.staticTexts["Merci, c'est signalé"])
        capture("v10-avis")
        // Le premier cercle, en haut à gauche.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.12, dy: 0.228)).tap()
        attendre(app.buttons["Fermer"])
        capture("v11-story")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.8, dy: 0.6)).tap()
        sleep(1)
        capture("v12-story-suivante")
        toucher(app.buttons["Fermer"])
        toucher(app.buttons["Carte"])
        sleep(5)
        capture("v13-carte")
        toucher(app.buttons["Messages"])
        sleep(1)
        capture("v14-messages")
        toucher(app.staticTexts["Awa Décor"])
        attendre(app.staticTexts["Équipe du samedi"])
        capture("v15-discussion")
        app.staticTexts["Et la musique ?"].firstMatch.press(forDuration: 0.8)
        attendre(app.buttons["Répondre"])
        capture("v16-menu-message")
        toucher(app.buttons["Répondre"])
        attendre(app.staticTexts["Réponse à Awa"])
        let champ = app.textFields["Message"]
        toucher(champ)
        champ.typeText("Je m'en occupe\n")
        attendre(app.staticTexts["Je m'en occupe"])
        capture("v17-reponse")
        // Retire la citation : son bouton « Annuler » ressemble à celui de la fenêtre des documents.
        toucher(app.buttons["Annuler"])
        toucher(app.buttons["Joindre"])
        toucher(app.buttons["Choisir un document"])
        // La première ouverture de Fichiers est lente dans le simulateur.
        let annuler = app.buttons.matching(NSPredicate(format: "label IN {'Cancel', 'Annuler'}")).firstMatch
        attendre(annuler, 90)
        capture("v18-document")
        annuler.tap()
        sleep(2)
        toucher(app.buttons["Retour"])
        toucher(app.buttons["Profil"])
        sleep(2)
        capture("v19-profil")
        app.swipeUp()
        app.swipeUp()
        sleep(1)
        capture("v20-profil-bas")
        toucher(app.buttons["Supprimer la page"])
        attendre(app.alerts["Supprimer la page ?"])
        app.alerts.buttons["Annuler"].tap()
    }

    func test1Compteur() {
        let app = lancer("framework.rust.compteur")
        toucher(app.buttons["Ajouter"])
        toucher(app.buttons["Ajouter"])
        attendre(app.staticTexts["2"])
        capture("1-compteur")
    }

    func test2Taches() {
        let app = lancer("framework.rust.taches")
        let champ = app.textFields["Nouvelle tâche"]
        toucher(champ)
        champ.typeText("Acheter du pain 😀\n")
        attendre(app.buttons["Acheter du pain 😀"])
        app.terminate()
        app.launch()
        attendre(app.buttons["Acheter du pain 😀"])
        capture("2-taches")
    }

    func test3Wenze() {
        let app = lancer("framework.rust.boutique")
        attendre(app.buttons["Se connecter"])
        capture("3-connexion")
        toucher(app.textFields["Identifiant"])
        app.textFields["Identifiant"].typeText("Awa Mbala")
        toucher(app.secureTextFields["Mot de passe"])
        app.secureTextFields["Mot de passe"].typeText("demo1234\n")
        refuserMotDePasse()
        attendre(app.staticTexts["Bonjour, Awa Mbala"])
        capture("4-accueil")
        toucher(app.buttons.containing(NSPredicate(format: "label BEGINSWITH 'Mangue'")).firstMatch)
        toucher(app.buttons["Plus"])
        capture("5-produit")
        toucher(app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Ajouter 3'")).firstMatch)
        toucher(app.buttons["Retour"])
        toucher(app.buttons["Catalogue"])
        attendre(app.textFields["Rechercher un produit"])
        capture("6-catalogue")
        toucher(app.buttons["Panier"])
        capture("7-panier")
        toucher(app.buttons["Commander"])
        attendre(app.staticTexts["Merci pour ta commande"])
        capture("8-confirmation")
        toucher(app.buttons["Retour"])
        toucher(app.buttons["Profil"])
        capture("9-profil")
    }

    func test4Palabre() {
        let app = lancer("framework.rust.discussion")
        toucher(app.textFields["Numéro de téléphone"])
        app.textFields["Numéro de téléphone"].typeText("0812345679")
        toucher(app.textFields["Nom"])
        app.textFields["Nom"].typeText("Awa iPhone")
        toucher(app.secureTextFields["Mot de passe"])
        app.secureTextFields["Mot de passe"].typeText("motdepasse\n")
        refuserMotDePasse()
        attendre(app.staticTexts["Awa iPhone, en ligne"])
        toucher(app.buttons["Ajouter un numéro"])
        toucher(app.textFields["Numéro de ton ami"])
        app.textFields["Numéro de ton ami"].typeText("0998765432\n")
        toucher(app.buttons["Écrire à Ben"])
        attendre(app.staticTexts["Dis bonjour à Ben !"])
        sleep(1)
        let champ = app.textFields["Message"]
        toucher(champ)
        // Le clavier de l'écran précédent finit peut-être de se fermer : on touche à nouveau.
        for _ in 0..<5 where !app.keyboards.firstMatch.waitForExistence(timeout: 2) { champ.tap() }
        sleep(1)
        champ.typeText("Salut Ben, on se voit samedi ?\n")
        attendre(app.staticTexts["Bien reçu : Salut Ben, on se voit samedi ?"])
        capture("10-discussion")
        toucher(app.buttons["Enregistrer un message vocal"])
        toucher(systeme.buttons["Allow"])
        sleep(3)
        toucher(app.buttons["Envoyer le message vocal"])
        toucher(app.buttons["Écouter"])
        attendre(app.staticTexts["Bien reçu : un fichier"])
        toucher(app.buttons["Joindre un fichier"])
        toucher(app.buttons["Position"])
        toucher(systeme.buttons["Allow While Using App"])
        attendre(app.buttons["Ouvrir la carte"], 30)
        sleep(5)
        capture("11-carte")
    }

    func test5Telephone() {
        let app = lancer("framework.rust.telephone")
        toucher(app.buttons["Maintenant"])
        toucher(systeme.buttons["Allow"])
        attendre(systeme.staticTexts["Elle vient de partir."])
        capture("12-notification")
        sleep(6)
        toucher(app.buttons["Où suis-je ?"])
        toucher(systeme.buttons["Allow While Using App"])
        attendre(app.staticTexts["-4.3250"], 30)
        capture("13-position")
        app.swipeDown()
        toucher(app.buttons["Choisir"])
        let photo = app.images.matching(NSPredicate(format: "label BEGINSWITH 'Photo,' OR identifier == 'PXGGridLayout-Info'")).firstMatch
        attendre(photo, 30)
        sleep(2)
        photo.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        attendre(app.buttons["Supprimer"], 20)
        capture("14-photo")
        toucher(app.buttons["Supprimer"])
        attendre(app.alerts["Supprimer la photo ?"])
        capture("15-question")
        toucher(app.alerts.buttons["Supprimer"])
        XCTAssertTrue(app.buttons["Supprimer"].waitForNonExistence(timeout: 5))
    }

    func test7Formulaire() {
        let app = lancer("framework.rust.formulaire")
        toucher(app.buttons["Départ"])
        toucher(app.buttons["Kinshasa"])
        toucher(app.buttons["Arrivée"])
        capture("17-liste")
        toucher(app.buttons["Matadi"])
        toucher(app.buttons["Jour du départ"])
        attendre(app.buttons["Valider"])
        capture("18-date")
        toucher(app.buttons["Valider"])
        toucher(app.buttons["Heure du départ"])
        attendre(app.buttons["Valider"])
        capture("19-heure")
        toucher(app.buttons["Valider"])
        attendre(app.sliders["Bagages"])
        app.sliders["Bagages"].adjust(toNormalizedSliderPosition: 0.5)
        toucher(app.switches["Aller-retour"].switches.firstMatch)
        attendre(app.buttons["Jour du retour"])
        app.swipeUp()
        toucher(app.buttons["J'accepte les conditions du voyage"])
        capture("20-formulaire")
        toucher(app.switches["Aller-retour"].switches.firstMatch)
        toucher(app.buttons["Préparer ma demande"])
        attendre(app.staticTexts["Demande prête"])
        capture("21-demande")
    }

    func test6ApplicationNeuve() {
        let app = lancer("com.exemple.premiere-app")
        attendre(app.staticTexts["Bonjour !"])
        capture("16-nouvelle-app")
    }
}
