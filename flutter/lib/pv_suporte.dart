// Personalização PV Suporte (PV Informática): marca exibida na tela inicial e no "Sobre".
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher_string.dart';

const kPvNavy = Color(0xFF0B2A5B);
const kPvCyan = Color(0xFF00B4D8);
const kPvGradient = LinearGradient(colors: [kPvNavy, kPvCyan]);
const kPvTagline = 'PV Informática — Suporte Remoto';
const kPvWhatsApp = '(61) 99993-3230';
const _kPvWhatsAppUrl = 'https://wa.me/5561999933230';

class PvBrandHeader extends StatelessWidget {
  final double logoSize;
  const PvBrandHeader({Key? key, this.logoSize = 56}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      margin: const EdgeInsets.all(8),
      padding: const EdgeInsets.symmetric(vertical: 12, horizontal: 8),
      decoration: BoxDecoration(
          gradient: kPvGradient, borderRadius: BorderRadius.circular(8)),
      child: Column(
        children: [
          Container(
            padding: const EdgeInsets.all(6),
            decoration: BoxDecoration(
                color: Colors.white, borderRadius: BorderRadius.circular(12)),
            child: Image.asset('assets/pv_logo.png',
                width: logoSize, height: logoSize, fit: BoxFit.contain),
          ),
          const SizedBox(height: 6),
          const Text('PV Suporte',
              style: TextStyle(
                  color: Colors.white,
                  fontSize: 18,
                  fontWeight: FontWeight.bold)),
          const Text(kPvTagline,
              textAlign: TextAlign.center,
              style: TextStyle(color: Colors.white, fontSize: 11)),
          const SizedBox(height: 4),
          InkWell(
            onTap: () => launchUrlString(_kPvWhatsAppUrl),
            child: const Text('WhatsApp $kPvWhatsApp',
                style: TextStyle(
                    color: Colors.white,
                    fontSize: 11,
                    decoration: TextDecoration.underline)),
          ),
        ],
      ),
    );
  }
}
