from flask import Flask
from flask_cors import CORS
import os
from .blueprints import airdropper_blueprint

app = Flask(__name__)
app.url_map.strict_slashes = False
CORS(app)
app.register_blueprint(airdropper_blueprint, url_prefix="/airdropper")

if __name__ == "__main__":
    app.run(debug=True, host="0.0.0.0", port=int(os.environ.get("PORT", 5000)))
