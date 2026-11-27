from setuptools import find_packages, setup
import os
from glob import glob

package_name = 'roarm_vision'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages',
            ['resource/' + package_name]),
        ('share/' + package_name, ['package.xml']),
        (os.path.join('share', package_name, 'launch'), glob('launch/*.py')),
        (os.path.join('share', package_name, 'models'), glob('models/*.tflite')),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='nishtha',
    maintainer_email='ginger1nishtha@gmail.com',
    description='TODO: Package description',
    license='TODO: License declaration',
    extras_require={
        'test': [
            'pytest',
        ],
    },
    entry_points={
        'console_scripts': [
            'face_tracker_node = roarm_vision.face_tracker_node:main',
            'arm_controller_node = roarm_vision.arm_controller_node:main',
            'json_bridge_node = roarm_vision.json_bridge_node:main',
        ],
    },
)
